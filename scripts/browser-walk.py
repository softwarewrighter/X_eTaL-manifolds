# Run with scripts/py (the uv venv .venv), never a system python.
"""Walk one demo's built page by keyboard and by touch, in headless
Chrome driven over the DevTools protocol through a pipe (standard
library only): the page is served from pages/ as GitHub Pages serves
it, its WebAssembly runs X_eTaL, and then

- keyboard: Tab is pressed until focus comes back round; every button
  and every turning view must have been reached;
- every group of control buttons must be named (aria-label), every
  button must have text or a name, every picture (svg role=img) a
  label: what the page's controls are, listed;
- Enter on the first unpressed control of the first group: it must
  become pressed (aria-pressed) and the page's text must change;
- Enter on the first glossary word: its explanation must open
  (aria-expanded);
- an arrow key on the first turning view: its label (which says how it
  is turned) must change;
- touch: a tap on the first unpressed control of the last group must
  press it, and a tap on the second glossary word must open it.

Prints one line per finding, the format the browser baselines pin.
    scripts/py scripts/browser-walk.py SLUG
Exit 1 if anything fails. This repository's own (not adapted from a
sibling).
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
import time
import functools
import http.server

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")


class Cdp:
    """The DevTools protocol over --remote-debugging-pipe: JSON messages, each ended by a NUL byte."""

    def __init__(self, profile):
        r_cmd, w_cmd = os.pipe()  # we write commands, Chrome reads fd 3
        r_out, w_out = os.pipe()  # Chrome writes fd 4, we read
        self.proc = subprocess.Popen(
            [CHROME, "--headless=new", "--disable-gpu", "--no-first-run", "--no-default-browser-check",
             f"--user-data-dir={profile}", "--remote-debugging-pipe", "--window-size=1400,1000", "about:blank"],
            close_fds=False, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
            preexec_fn=lambda: (os.dup2(r_cmd, 3), os.dup2(w_out, 4)))
        os.close(r_cmd)
        os.close(w_out)
        self.w = os.fdopen(w_cmd, "wb", buffering=0)
        self.r = os.fdopen(r_out, "rb", buffering=0)
        self.buf = b""
        self.n = 0
        self.session = None

    def _read(self):
        while b"\0" not in self.buf:
            chunk = self.r.read(65536)
            if not chunk:
                raise RuntimeError("chrome closed the pipe")
            self.buf += chunk
        msg, self.buf = self.buf.split(b"\0", 1)
        return json.loads(msg)

    def send(self, method, params=None, session=True):
        self.n += 1
        m = {"id": self.n, "method": method, "params": params or {}}
        if session and self.session:
            m["sessionId"] = self.session
        self.w.write(json.dumps(m).encode() + b"\0")
        while True:
            reply = self._read()
            if reply.get("id") == self.n:
                if "error" in reply:
                    raise RuntimeError(f"{method}: {reply['error']}")
                return reply.get("result", {})

    def js(self, expr):
        r = self.send("Runtime.evaluate", {"expression": expr, "returnByValue": True, "awaitPromise": True})
        if "exceptionDetails" in r:
            raise RuntimeError(f"page script failed: {r['exceptionDetails'].get('text')}")
        return r["result"].get("value")

    def key(self, key, code, vk, text=None):
        for kind in ("keyDown", "keyUp"):
            p = {"type": kind, "key": key, "code": code, "windowsVirtualKeyCode": vk}
            if text and kind == "keyDown":
                p["text"] = text
            self.send("Input.dispatchKeyEvent", p)

    def tap(self, x, y):
        self.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [{"x": x, "y": y}]})
        self.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})

    def close(self):
        try:
            self.send("Browser.close", session=False)
        except Exception:
            pass
        try:
            self.proc.wait(timeout=10)
        except Exception:
            self.proc.kill()


def serve():
    """pages/ under /X_eTaL-manifolds/, on a free port, as GitHub Pages serves it."""
    site = tempfile.mkdtemp()
    os.symlink(os.path.join(ROOT, "pages"), os.path.join(site, "X_eTaL-manifolds"))
    class Quiet(http.server.SimpleHTTPRequestHandler):
        def log_message(self, *args):
            pass
    handler = functools.partial(Quiet, directory=site)
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, port, site


# Marks every element the walk counts, so focus can be named.
MARK = r"""(() => {
  const els = [...document.querySelectorAll('button, svg.turning')];
  els.forEach((e, i) => e.setAttribute('data-walk', String(i)));
  return els.length;
})()"""

CONTROLS = r"""(() => {
  const out = [];
  document.querySelectorAll('[role=group]').forEach(g => {
    const names = [...g.querySelectorAll('button')].map(b => (b.textContent || b.getAttribute('aria-label') || '').trim());
    out.push({label: g.getAttribute('aria-label') || '', buttons: names});
  });
  const nameless = [...document.querySelectorAll('button')].filter(b => !(b.textContent || '').trim() && !b.getAttribute('aria-label')).length;
  const unlabeled = [...document.querySelectorAll('svg[role=img]')].filter(s => !(s.getAttribute('aria-label') || '').trim()).length;
  const marks = document.querySelectorAll('button.term').length;
  return {groups: out, nameless, unlabeled, marks};
})()"""


def main(slug):
    if not os.path.isfile(os.path.join(ROOT, "pages", slug, "index.html")):
        print(f"browser-walk: no pages/{slug} (just pages)", file=sys.stderr)
        return 1
    server, port, site = serve()
    profile = tempfile.mkdtemp()
    cdp = Cdp(profile)
    failed = []
    try:
        target = cdp.send("Target.createTarget", {"url": "about:blank"}, session=False)["targetId"]
        cdp.session = cdp.send("Target.attachToTarget", {"targetId": target, "flatten": True}, session=False)["sessionId"]
        cdp.send("Page.enable")
        cdp.send("Runtime.enable")
        cdp.send("Emulation.setTouchEmulationEnabled", {"enabled": True, "maxTouchPoints": 1})
        cdp.send("Page.navigate", {"url": f"http://127.0.0.1:{port}/X_eTaL-manifolds/{slug}/"})
        # Wait until X_eTaL has run: the analysis frame is there and nothing says it is still running.
        ready = False
        for _ in range(240):
            time.sleep(0.5)
            ready = cdp.js("!!document.querySelector('[data-frame=analysis]') && !/is running|follows when it has run/.test(document.body.innerText)")
            if ready:
                break
        if not ready:
            print("walk: the page did not finish running")
            return 1
        total = cdp.js(MARK)
        stops = cdp.js("document.querySelectorAll('a[href], button, [tabindex]:not([tabindex=\"-1\"])').length")
        info = cdp.js(CONTROLS)
        print(f"controls: {len(info['groups'])} groups of buttons, {info['marks']} glossary words")
        for g in info["groups"]:
            if not g["label"]:
                failed.append(f"a group of buttons has no name: {g['buttons'][:3]}")
            print(f"control: {g['label'] or '(unnamed)'}: {' / '.join(g['buttons'])}")
        if info["nameless"]:
            failed.append(f"{info['nameless']} buttons have neither text nor a name")
        if info["unlabeled"]:
            failed.append(f"{info['unlabeled']} pictures have no label")
        # Keyboard: Tab round the page.
        seen = set()
        cdp.js("document.activeElement && document.activeElement.blur(); window.scrollTo(0, 0)")
        for _ in range(stops + 10):
            cdp.key("Tab", "Tab", 9)
            w = cdp.js("(document.activeElement && document.activeElement.getAttribute('data-walk')) || ''")
            if w:
                seen.add(w)
        print(f"keyboard: Tab reached {len(seen)} of {total} buttons and turning views")
        if len(seen) < total:
            failed.append(f"Tab reached {len(seen)} of {total}")

        def focus_by_tab(selector):
            # Tab (from the top) until the element matching selector has the focus.
            want = cdp.js(f"(document.querySelector({json.dumps(selector)}) || {{getAttribute: () => null}}).getAttribute('data-walk')")
            if want is None:
                return False
            cdp.js("document.activeElement && document.activeElement.blur(); window.scrollTo(0, 0)")
            for _ in range(stops + 5):
                cdp.key("Tab", "Tab", 9)
                if cdp.js("(document.activeElement && document.activeElement.getAttribute('data-walk')) || ''") == want:
                    return True
            return False

        text = "document.querySelector('main').innerText"
        # Enter on an unpressed control of the first group.
        first = "[role=group] button[aria-pressed=false]"
        if cdp.js(f"!!document.querySelector({json.dumps(first)})"):
            cdp.js(f"document.querySelector({json.dumps(first)}).setAttribute('data-try', 'enter')")
            before = cdp.js(text)
            ok = focus_by_tab("[data-try=enter]")
            name = cdp.js("document.querySelector('[data-try=enter]').textContent.trim()")
            cdp.key("Enter", "Enter", 13, "\r")
            time.sleep(0.3)
            pressed = cdp.js("document.querySelector('[data-try=enter]').getAttribute('aria-pressed')")
            changed = cdp.js(text) != before
            print(f"keyboard: Enter on \"{name}\": {'pressed' if pressed == 'true' else 'not pressed'}, the page {'changed' if changed else 'did not change'}")
            if not (ok and pressed == "true" and changed):
                failed.append(f"Enter on {name}")
        # Enter on the first glossary word.
        if cdp.js("!!document.querySelector('button.term')"):
            cdp.js("document.querySelector('button.term').setAttribute('data-try', 'mark')")
            ok = focus_by_tab("[data-try=mark]")
            cdp.key("Enter", "Enter", 13, "\r")
            time.sleep(0.2)
            open_ = cdp.js("document.querySelector('[data-try=mark]').getAttribute('aria-expanded')")
            print(f"keyboard: Enter on the first glossary word: {'opened' if open_ == 'true' else 'not opened'}")
            if not (ok and open_ == "true"):
                failed.append("Enter on a glossary word")
            cdp.key("Enter", "Enter", 13, "\r")
        # An arrow key on the first turning view.
        if cdp.js("!!document.querySelector('svg.turning')"):
            cdp.js("document.querySelector('svg.turning').setAttribute('data-try', 'turn')")
            before = cdp.js("document.querySelector('[data-try=turn]').getAttribute('aria-label')")
            ok = focus_by_tab("[data-try=turn]")
            cdp.key("ArrowRight", "ArrowRight", 39)
            time.sleep(0.2)
            after = cdp.js("document.querySelector('[data-try=turn]').getAttribute('aria-label')")
            print(f"keyboard: an arrow key on the turning view {'turned it' if after != before else 'did not turn it'}")
            if not (ok and after != before):
                failed.append("arrow key on the turning view")
        # Touch: a tap on an unpressed control of the last group, and on the second glossary word.

        def tap_on(selector):
            rect = cdp.js(f"""(() => {{ const e = document.querySelector({json.dumps(selector)}); e.scrollIntoView({{block: 'center'}});
                const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }})()""")
            time.sleep(0.1)
            cdp.tap(rect[0], rect[1])
            time.sleep(0.3)

        groups = cdp.js("document.querySelectorAll('[role=group]').length")
        if groups:
            cdp.js("(() => { const gs = document.querySelectorAll('[role=group]'); const b = gs[gs.length - 1].querySelector('button[aria-pressed=false]'); if (b) b.setAttribute('data-try', 'tap'); })()")
            if cdp.js("!!document.querySelector('[data-try=tap]')"):
                name = cdp.js("document.querySelector('[data-try=tap]').textContent.trim()")
                tap_on("[data-try=tap]")
                pressed = cdp.js("document.querySelector('[data-try=tap]').getAttribute('aria-pressed')")
                print(f"touch: a tap on \"{name}\": {'pressed' if pressed == 'true' else 'not pressed'}")
                if pressed != "true":
                    failed.append(f"tap on {name}")
        if cdp.js("document.querySelectorAll('button.term').length > 1"):
            cdp.js("document.querySelectorAll('button.term')[1].setAttribute('data-try', 'tapmark')")
            tap_on("[data-try=tapmark]")
            open_ = cdp.js("document.querySelector('[data-try=tapmark]').getAttribute('aria-expanded')")
            print(f"touch: a tap on the second glossary word: {'opened' if open_ == 'true' else 'not opened'}")
            if open_ != "true":
                failed.append("tap on a glossary word")
    finally:
        cdp.close()
        server.shutdown()
        shutil.rmtree(profile, ignore_errors=True)
        shutil.rmtree(site, ignore_errors=True)
    for f in failed:
        print(f"FAIL: {f}")
    print("walk: ok" if not failed else "walk: FAIL")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
