//! Part 2's page (opened at ?part=2): the arc of frames; the procedure
//! worked in full; a chosen repetition's set drawn as its updates'
//! columns in the set's top three directions, turning in three
//! dimensions, with that repetition's nine sets measured; the five
//! repetitions as comparison tables. Presentation only: every number
//! and point is one X_eTaL printed.

use std::rc::Rc;

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, functions, mark, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::shared::{block, block_program, core, picture, picture_program, Block, Picture, COLUMNS, PICTURED, REPS, SETS};
use crate::text2 as text;

fn show(x: f64) -> String {
    if x != 0.0 && (x.abs() < 0.00005 || x.abs() >= 1e6) {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

fn count(x: f64) -> String {
    format!("{}", x.round() as i64)
}

fn span(lo: f64, hi: f64, f: fn(f64) -> String) -> String {
    if lo == hi {
        f(lo)
    } else {
        format!("{} to {}", f(lo), f(hi))
    }
}

fn buttons(label: &str, names: &[String], chosen: usize, pick: Callback<usize>) -> Html {
    html! {
        <div class="controls" role="group" aria-label={label.to_string()}>
            { for names.iter().enumerate().map(|(k, n)| {
                let pick = pick.clone();
                html! { <button class={classes!((chosen == k).then_some("on"))} onclick={Callback::from(move |_| pick.emit(k))} aria-pressed={if chosen == k { "true" } else { "false" }}>{ n.clone() }</button> }
            }) }
        </div>
    }
}

const SHARING: &str = "#1c7ed6";
const NOTHING: &str = "#e8590c";
const PLANE: &str = "#2b8a3e";

/// Set j's tasks: the first ten of tasks 1 to 20 were made to share (blue), the rest not (orange).
fn scene(pic: &Picture, j: usize) -> Scene {
    let points = pic
        .columns
        .iter()
        .enumerate()
        .map(|(i, at)| {
            let made_to_share = j != 2 && i / COLUMNS < 10;
            Point { at: *at, color: if made_to_share { SHARING.into() } else { NOTHING.into() }, label: String::new() }
        })
        .collect();
    let segments = pic.shared.iter().map(|d| Segment { from: [0.0; 3], to: *d, color: PLANE.into(), arrow: true }).collect();
    Scene { points, segments, wires: vec![] }
}

fn set_row(b: &Block, s: usize, j: usize) -> Vec<Cell> {
    let m = b.set(s, j);
    vec![
        Cell::measured(show(m.top2)),
        Cell::measured(format!("{}, {}, {}", show(m.shares[0]), show(m.shares[1]), show(m.shares[2]))),
        Cell::measured(format!("{} and {}", show(m.angles.0), show(m.angles.1))),
        Cell::measured(show(m.distance)),
        Cell::measured(count(m.directions)),
    ]
}

const SET_MEASURES: [&str; 5] = [
    "share of the variance, top two",
    "shares of the first three directions",
    "angles from the shared plane (radians)",
    "distance from the shared plane",
    "directions for 0.9",
];

#[derive(Properties, PartialEq)]
struct ViewProps {
    b: Rc<Block>,
}

type Choice = (usize, usize);

#[function_component(SetView)]
fn set_view(props: &ViewProps) -> Html {
    let b = &props.b;
    // (repetition, pictured set), and the choice before for the sentence of change.
    let choice = use_state(|| ((0usize, 0usize), None::<Choice>));
    let ((s, k), before) = *choice;
    let j = PICTURED[k].0;
    let got = use_state(|| None::<(Choice, Result<Picture, String>)>);
    {
        let got = got.clone();
        let want = (s, k);
        let stale = got.as_ref().is_none_or(|(at, _)| *at != want);
        use_effect_with(want, move |_| {
            let timer = stale.then(|| Timeout::new(30, move || got.set(Some((want, picture(want.0, PICTURED[want.1].0))))));
            move || drop(timer)
        });
    }
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let a = angle.clone(); Callback::from(move |n: Angle| a.set(n)) };
    let pick = |which: usize| {
        let ch = choice.clone();
        Callback::from(move |v: usize| {
            let (now, _) = *ch;
            let next = if which == 0 { (v, now.1) } else { (now.0, v) };
            ch.set((next, Some(now)));
        })
    };
    let rep_names: Vec<String> = (1..=REPS).map(|i| format!("repetition {i}")).collect();
    let set_names: Vec<String> = PICTURED.iter().map(|(_, n)| n.to_string()).collect();
    let here = |(s, k): Choice| format!("repetition {}, {}", s + 1, PICTURED[k].1);
    let change = match before {
        Some(c) if c != (s, k) => {
            let (was, now) = (b.set(c.0, PICTURED[c.1].0), b.set(s, j));
            format!(
                "From {} to {}: {}; {}.",
                here(c), here((s, k)),
                lesson::narrate::moved("the top two directions' share of the variance", was.top2, now.top2),
                lesson::narrate::moved("their distance from the shared plane", was.distance, now.distance)
            )
        }
        _ => "Choose a repetition and a set; the sentence here then says how the top two's share and distance moved.".to_string(),
    };
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let waiting = got.as_ref().is_none_or(|(at, _)| *at != (s, k));
    let carrying = if waiting { format!("X_eTaL is running: the procedure on {} and the updates' columns in its top three directions; the picture shows the one before until then.", here((s, k))) } else { String::new() };
    let picture_html = match &*got {
        Some((at, Ok(pic))) => html! {
            <figure class="turning">
                <Turning scene={scene(pic, PICTURED[at.1].0)} angle={*angle} {turned} size={460.0}
                    label={format!("{}: the 160 columns of the 20 updates in the set's top three directions, and the shared plane's two directions, turned {yaw} degrees round and {pitch} degrees toward you", here(*at))} />
                <figcaption>{ format!("{}: the 8 columns of each of the 20 updates (160 points) in the coordinates of the set's top three directions, and the shared plane's two directions (green arrows). Turned {yaw} degrees round and {pitch} degrees toward you.", here(*at)) }{ mark(true) }</figcaption>
            </figure>
        },
        Some((_, Err(e))) => html! { <p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p> },
        None => html! { <p class="note">{ "The picture follows when it has run." }</p> },
    };
    let rows: Vec<(&str, Vec<Cell>)> = SETS.iter().enumerate().map(|(jj, n)| (*n, set_row(b, s, jj))).collect();
    let now = b.set(s, j);
    html! {
        <section class="space" id="sets">
            <h2>{ "The sets, drawn and measured" }</h2>
            { p("Choose a repetition and a set: X_eTaL runs the procedure on that set's 20 updates and draws each update's 8 columns as points in the coordinates of the set's top three directions (the directions are found from the centered updates; the points drawn are the updates' own columns, not centered; the drawing keeps three of the eight directions). Green arrows: the shared plane's two directions, in the same coordinates.") }
            { buttons("the repetition", &rep_names, s, pick(0)) }
            { buttons("the set drawn", &set_names, k, pick(1)) }
            <p class="note" role="status">{ carrying }</p>
            <div class="figure">
                { picture_html }
                <figure>
                    <p class="note">{ legend(PICTURED[k].0) }</p>
                    <p class="prose" role="status">{ change }</p>
                    { p(&format!("This set's top two directions explain {} of the variance and lie {} from the shared plane (angles {} and {}); {} directions explain 0.9.", show(now.top2), show(now.distance), show(now.angles.0), show(now.angles.1), count(now.directions))) }
                    { p("Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
            <h3>{ format!("Repetition {}: the nine sets", s + 1) }</h3>
            { comparison(&SET_MEASURES, &rows, &[
                format!("The chance level: 1000 random planes lie {} from repetition 1's shared plane on average, the nearest {}. Random planes are drawn alike in every direction, so the same level holds for every repetition's plane.", show(b.chance.0), show(b.chance.1)),
            ]) }
        </section>
    }
}

fn worked(b: &Block) -> Html {
    let w = &b.worked;
    let list = |v: &[f64]| v.iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ");
    let plane: Vec<String> = w.plane.chunks(2).map(|r| format!("({}, {})", show(r[0]), show(r[1]))).collect();
    let first = b.set(0, 0);
    html! {
        <section class="panel" id="worked">
            <h2>{ "Worked in full: the procedure on twenty updates" }</h2>
            { p("Repetition 1, tasks 1 to 20 trained (ten made to share a plane). Their twenty 8 by 8 updates, their mean subtracted, stood side by side: an 8 by 160 matrix M. C = M M' is 8 by 8.") }
            { p(&format!("C's eigenvalues, the variance along each direction, largest first: {}. Their sum: {}.", list(&w.eigenvalues), show(w.total))) }
            { p(&format!("Each divided by the sum, the shares: {}. Added up in order: {}. The share first reaches 0.9 at direction {}, so the paper's rule with tau = 0.9 keeps {} directions.", list(&w.shares), list(&w.added), count(w.directions), count(w.directions))) }
            { p(&format!("The top two directions, as the rows of an 8 by 2 matrix P: {}.", plane.join(", "))) }
            { p(&format!("The angles from the shared plane U to P, the arcsines of the singular values of (I - P P') U: {} and {} radians; the distance, sqrt({}^2 + {}^2) = {}.", show(w.angles.0), show(w.angles.1), show(w.angles.0), show(w.angles.1), show(first.distance))) }
        </section>
    }
}

fn analysis(b: &Block) -> Html {
    let rows: Vec<(&str, Vec<Cell>)> = SETS
        .iter()
        .zip(&b.over)
        .map(|(n, o)| {
            (*n, vec![
                Cell::measured(span(o.top2.0, o.top2.1, show)),
                Cell::measured(span(o.distance.0, o.distance.1, show)),
                Cell::measured(span(o.directions.0, o.directions.1, count)),
            ])
        })
        .collect();
    let o = &b.over;
    let sentences = vec![
        format!(
            "The ten that share: the top two explain {} and lie {} from the shared plane. Sharing nothing: {} and {}. Untrained: {} and {}. Random planes lie {} from it on average, the nearest of 1000 {}.",
            span(o[1].top2.0, o[1].top2.1, show), span(o[1].distance.0, o[1].distance.1, show),
            span(o[2].top2.0, o[2].top2.1, show), span(o[2].distance.0, o[2].distance.1, show),
            span(o[3].top2.0, o[3].top2.1, show), span(o[3].distance.0, o[3].distance.1, show),
            show(b.chance.0), show(b.chance.1)
        ),
        format!(
            "At the sharing set's own size, ten updates: sharing nothing {} and {}; untrained {} and {}. Fewer updates leave the top two a larger share by chance, which is why the controls are run at both sizes.",
            span(o[7].top2.0, o[7].top2.1, show), span(o[7].distance.0, o[7].distance.1, show),
            span(o[8].top2.0, o[8].top2.1, show), span(o[8].distance.0, o[8].distance.1, show)
        ),
        format!(
            "Ten sharing among twenty: {} and {}; their true updates {} and {}. B alone: {} and {}; after a change of gauge, {} and {}.",
            span(o[0].top2.0, o[0].top2.1, show), span(o[0].distance.0, o[0].distance.1, show),
            span(o[4].top2.0, o[4].top2.1, show), span(o[4].distance.0, o[4].distance.1, show),
            span(o[5].top2.0, o[5].top2.1, show), span(o[5].distance.0, o[5].distance.1, show),
            span(o[6].top2.0, o[6].top2.1, show), span(o[6].distance.0, o[6].distance.1, show)
        ),
    ];
    let reps: Vec<String> = (1..=REPS).map(|i| format!("repetition {i}")).collect();
    let gauge: Vec<(&str, Vec<Cell>)> = reps
        .iter()
        .enumerate()
        .map(|(s, n)| {
            (n.as_str(), vec![
                Cell::measured(show(b.set(s, 0).distance)),
                Cell::measured(show(b.set(s, 5).distance)),
                Cell::measured(show(b.set(s, 6).distance)),
            ])
        })
        .collect();
    let tasks: Vec<(&str, Vec<Cell>)> = reps
        .iter()
        .zip(&b.tasks)
        .map(|(n, t)| {
            (n.as_str(), vec![
                Cell::measured(format!("{} and {}", show(t.train), show(t.held))),
                Cell::measured(show(t.fit_most)),
                Cell::measured(format!("{} and {}", show(t.true_sharing), show(t.true_nothing))),
                Cell::measured(show(t.relative_most)),
            ])
        })
        .collect();
    html! { <>
        <h3>{ "Each set over the five repetitions (smallest to largest)" }</h3>
        { comparison(&["share of the variance, top two", "distance from the shared plane", "directions for 0.9"], &rows, &sentences) }
        <h3>{ "The gauge: the distance from the shared plane, repetition by repetition" }</h3>
        { comparison(&["the updates B A", "B alone", "B after a change of gauge"], &gauge, &[
            "A change of gauge changes no update: the procedure on the updates after it gives the same numbers to 1e-9 (a check on the command line).".to_string(),
        ]) }
        <h3>{ "The training: what the 30 tasks of each repetition learned" }</h3>
        { comparison(&["mean loss, trained on and held out", "largest distance from a task's closest plane of rank 2", "mean distance from the true plane, sharing and not", "largest |Delta - Delta*| / |Delta*|"], &tasks, &[
            "The closest plane of rank 2 is part 1's fit, on each task's own examples; the true plane differs from it by the noise. Delta is a task's trained update B A, Delta* its true one, and |M| the square root of the sum of M's squared entries. One task of repetition 4 ended farther from its closest plane than the others, still inside the check's 0.01: 400 steps did not bring it all the way.".to_string(),
        ]) }
        { for text::ANALYSIS.iter().map(|t| p(t)) }
    </> }
}

#[function_component(Part2)]
pub fn part2() -> Html {
    // The records read and measured after the page is drawn.
    let got = use_state(|| None::<Result<Rc<Block>, String>>);
    {
        let got = got.clone();
        let pending = got.is_none();
        use_effect_with(pending, move |_| {
            let timer = pending.then(|| Timeout::new(60, move || got.set(Some(block().map(Rc::new)))));
            move || drop(timer)
        });
    }
    let src = block_program();
    let picture_tail = picture_program(1, 1)[core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{picture_tail}"));
    let status = match &*got {
        Some(Err(e)) => format!("X_eTaL stopped: {e}"),
        Some(Ok(_)) => "All five repetitions read: 150 trained updates from their records, the procedure run on 45 sets.".to_string(),
        None => "X_eTaL is running: reading the 150 trained updates and running the procedure on 45 sets...".to_string(),
    };
    let ok = got.as_ref().and_then(|r| r.as_ref().ok()).cloned();
    let settings = ok.as_ref().map(|b| {
        let s = &b.settings;
        p(&format!(
            "The settings, as the program has them: an {} by {} layer, updates of rank {}, {} examples per task (and as many held out), noise {}, the rate {} for {} steps, {} tasks of which {} share a plane.",
            count(s[0]), count(s[0]), count(s[1]), count(s[2]), s[3], s[4], count(s[5]), count(s[6]), count(s[7])
        ))
    });
    let body = match &ok {
        Some(b) => html! { <>
            { worked(b) }
            <SetView b={b.clone()} />
        </> },
        None => html! {},
    };
    let after = ok.as_ref().map(|b| analysis(b)).unwrap_or_default();
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("geometric-weight-updates".into())}>
        <header>{ header("Geometric weight updates, part 2: do many updates share a plane?", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|t| p(t)) }
                <p class="links"><a href="./">{ "Part 1: one update learned seven ways" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Rationale, "The idea: a procedure beside its controls, on the update itself", html! { <>{ for text::RATIONALE.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|t| p(t)) }</> }) }
            { frame(INTUITION, "The intuition: arrows on a sheet", html! { <>{ for text::INTUITION.iter().map(|t| p(t)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: the top directions of stacked updates", html! { <>{ for text::MATHEMATICS.iter().map(|t| p(t)) }</> }) }
            { frame(EXPERIMENT, "The experiment: thirty tasks, nine sets, five repetitions", html! { <>
                { for text::EXPERIMENT.iter().map(|t| p(t)) }
                { for settings }
            </> }) }
            { frame(RUN, "The run: 150 updates trained offline, read back here", html! { <>
                { for text::RUN.iter().map(|t| p(t)) }
                <pre class="note">{ crate::shared::RUNS }</pre>
            </> }) }
            <section class="panel"><p class="notice" role="status">{ status }</p></section>
            { body }
            { frame(ANALYSIS, "The analysis: the shared plane beside its controls", after) }
            { frame(EXTENSION, "Beyond this page", html! { <>{ for text::EXTENSION.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Summary, "What this page showed", html! { <>{ for text::SUMMARY.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Next, "What is next", html! { <ul>{ for text::NEXT.iter().map(|t| li(t)) }</ul> }) }
            <section class="panel">
                <h2>{ "Every idea on this page, explained simply" }</h2>
                <p class="note">{ "The same explanations the underlined words open, in one place. Open any of them." }</p>
                { index(&texts) }
            </section>
            <section class="panel code" id="code">
                <h2>{ "The code, for those who want it" }</h2>
                { for text::CODE.iter().map(|t| p(t)) }
                <h3>{ "Every library function the program calls" }</h3>
                { functions(&src) }
                <h3>{ "The program the page runs" }</h3>
                { linker.block(&src) }
                { p("And to draw one set (here repetition 1, tasks 1 to 20 trained; the buttons choose the numbers):") }
                { linker.block(&picture_tail) }
                <p class="links"><a href="../doc/demos-geometric-weight-updates-shared-subspace.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}

/// The picture's legend, for the set drawn (the program's set index).
fn legend(j: usize) -> &'static str {
    match j {
        0 => "Blue points: columns of the updates of tasks 1 to 10, made to share a plane. Orange points: columns of tasks 11 to 20's, each with its own plane. Green arrows: the shared plane's directions.",
        2 => "Orange points: columns of tasks 11 to 30's updates, each with its own plane; no task in this set shares. Green arrows: the shared plane's directions.",
        _ => "Blue points: columns of tasks 1 to 10's updates, untrained, so they share nothing. Orange points: columns of tasks 11 to 20's, untrained. Green arrows: the shared plane's directions.",
    }
}
