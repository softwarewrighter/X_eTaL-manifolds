//! The page, on the shared teaching shell and turning view: the arc of
//! frames; one Grassmann step worked in full and the gauge worked; a
//! rank-1 update in three dimensions, its free arrow and its unit arrow
//! turning toward the true line; each way's five runs as curves of the
//! loss and of the distance from the true plane by step; the record as
//! the comparison table. Presentation only: every number, point and
//! curve is one X_eTaL printed.

use std::rc::Rc;

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use lesson::explain::definition;
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, functions, mark, own_function, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::model::{first, first_program, way, way_program, First, Way, BUDGET, SEEDS, WAYS};
use crate::text;

fn show(x: f64) -> String {
    if x != 0.0 && (x.abs() < 0.00005 || x.abs() >= 1e6) {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

/// Steps to 0.1% of the fit's loss as read: a count, or that the budget ran out.
fn steps(n: f64) -> String {
    if n as usize > BUDGET {
        format!("over {BUDGET}")
    } else {
        format!("{n}")
    }
}

fn span(lo: f64, hi: f64, f: fn(f64) -> String) -> String {
    if lo == hi {
        f(lo)
    } else {
        format!("{} to {}", f(lo), f(hi))
    }
}

const COLORS: [&str; 8] = ["#e8590c", "#f08c00", "#868e96", "#2b8a3e", "#1c7ed6", "#7048e8", "#c2255c", "#212529"];
/// The gauge-changed free start and the second threshold are dashed:
/// their curves lie near the first free start's and the first threshold's.
const DASHES: [&str; 8] = ["", "6 5", "", "", "", "", "6 5", "2 4"];
const LINE: &str = "#1c7ed6";
const FREE: &str = "#e8590c";
const UNIT: &str = "#2b8a3e";
const START: &str = "#adb5bd";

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

fn matrix(caption: &str, v: &[f64], cols: usize) -> Html {
    html! {
        <table class="numbers">
            <caption>{ caption.to_string() }</caption>
            { for v.chunks(cols).map(|r| html! { <tr>{ for r.iter().map(|x| html! { <td>{ show(*x) }</td> }) }</tr> }) }
        </table>
    }
}

fn worked(f: &First) -> Html {
    let w = &f.worked;
    let g = &f.gauged;
    html! { <>
        <section class="space" id="worked">
            <h3>{ "Worked in full: one Grassmann step" }{ mark(true) }</h3>
            { p("Start 1, the Grassmann way's first step. Every number is printed by the program.") }
            <div class="figure">
                { matrix("U0, the start: two orthonormal columns", &w.u0, 2) }
                { matrix("dL/dU = G C', the plain gradient", &w.grad, 2) }
                { matrix("(I - U0 U0') G C', its horizontal part", &w.tangent, 2) }
                { matrix("U1, after the step", &w.u1, 2) }
            </div>
            { matrix("C = U0' Dls, the coefficients solved for U0 (2 by 8)", &w.c, 8) }
            { p("The gradient and its horizontal part are the same table here, and that is no slip: at the solved C, U0'G is dL/dC, which is 0, so the gradient already lies off the plane. The projection is still applied, since it matters wherever C is not solved.") }
            { p(&format!("The step is D = -0.1 times the horizontal part. Its two singular values are s = {} and {}, whose squares add up to the square of |D|, 0.1 times the horizontal part's size: the plane turns by those angles, U1 = U0 V cos(S) V' + Q sin(S) V' for D = Q S V', and the coefficients are solved again for U1.", show(w.s[0]), show(w.s[1]))) }
            { p(&format!("The loss was {} with U0's coefficients solved and is {} after the step; the distance from the true plane U* was {} and is {}.", show(w.loss.0), show(w.loss.1), show(w.miss.0), show(w.miss.1))) }
        </section>
        <section class="space" id="gauge">
            <h3>{ "Worked: the gauge" }{ mark(true) }</h3>
            { p(&format!(
                "The free factors of start 1 after 400 steps, B and A, and the pair B R, R^-1 A with R = diag(2, 0.5): the two updates differ by {} (|B A - (B R)(R^-1 A)|), yet |B| is {} against {} and the balance |B'B - A A'| {} against {}. The model computes the same thing with either pair.",
                exact(g.gap), show(g.norm_b.0), show(g.norm_b.1), show(g.balance.0), show(g.balance.1)
            )) }
        </section>
    </> }
}

fn toy_scene(f: &First, k: usize) -> Scene {
    let l = f.line;
    let fr = &f.frames[k];
    let segments = vec![
        Segment { from: [-1.5 * l[0], -1.5 * l[1], -1.5 * l[2]], to: [1.5 * l[0], 1.5 * l[1], 1.5 * l[2]], color: LINE.into(), arrow: false },
        Segment { from: [0.0; 3], to: f.frames[0].u, color: START.into(), arrow: true },
        Segment { from: [0.0; 3], to: fr.b, color: FREE.into(), arrow: true },
        Segment { from: [0.0; 3], to: fr.u, color: UNIT.into(), arrow: true },
    ];
    let points = vec![Point { at: [0.0; 3], color: "#495057".into(), label: "0".into() }];
    Scene { points, segments, wires: vec![] }
}

#[derive(Properties, PartialEq)]
struct FirstProps {
    f: Rc<First>,
}

#[function_component(ToyView)]
fn toy_view(props: &FirstProps) -> Html {
    let f = &props.f;
    let stops = [0usize, 5, 10, 15];
    let names: Vec<String> = stops.iter().map(|k| if *k == 0 { "the start".to_string() } else { format!("after {} steps", 4 * k) }).collect();
    let chosen = use_state(|| 3usize);
    let before = use_state(|| None::<usize>);
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let pick = { let (c, b) = (chosen.clone(), before.clone()); Callback::from(move |k: usize| { b.set(Some(*c)); c.set(k); }) };
    let k = stops[*chosen];
    let fr = &f.frames[k];
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let change = match *before {
        Some(b) if b != *chosen => {
            let fb = &f.frames[stops[b]];
            format!("From {} to {}: {}; {}; {}.", names[b], names[*chosen],
                lesson::narrate::moved("the free arrow's angle to the line", fb.angle_b, fr.angle_b),
                lesson::narrate::moved("the unit arrow's", fb.angle_u, fr.angle_u),
                lesson::narrate::moved("the free arrow's length", fb.len_b, fr.len_b))
        }
        _ => "Choose a step; the sentence here then says how the angles and the free arrow's length moved.".to_string(),
    };
    html! {
        <section class="space" id="picture">
            <h2>{ "Rank 1 in three dimensions: the arrow and the line" }</h2>
            { p("A 3 by 3 layer whose frozen weight is 0, its true update of rank 1 along a seeded line (blue), learned from 12 examples with a little noise. Orange: the free factors' column b, nothing holding its length. Green: the Grassmann step's unit column u, its coefficients solved. Gray: where both start. Both are drawn from the origin; a line is the same whichever way its arrow points.") }
            { buttons("the step shown", &names, *chosen, pick) }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={toy_scene(f, k)} angle={*angle} {turned} size={420.0}
                        label={format!("the true line, the start and the two arrows {}, turned {yaw} degrees round and {pitch} degrees toward you", names[*chosen])} />
                    <figcaption>{ format!("{}: the free arrow {} from the line and {} long; the unit arrow {} from it. Turned {yaw} degrees round and {pitch} degrees toward you.", names[*chosen], show(fr.angle_b), show(fr.len_b), show(fr.angle_u)) }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <p class="note">{ "Blue line: the true column space. Orange arrow: the free factors' b. Green arrow: the Grassmann step's u. Gray arrow: the start of both." }</p>
                    <p class="prose" role="status">{ change }</p>
                    { p(&format!("The free arrow's angle to the line (radians), every 4 steps: {}.", f.frames.iter().map(|x| show(x.angle_b)).collect::<Vec<_>>().join(", "))) }
                    { p(&format!("The unit arrow's: {}.", f.frames.iter().map(|x| show(x.angle_u)).collect::<Vec<_>>().join(", "))) }
                    { p(&format!("The free arrow's length: {}.", f.frames.iter().map(|x| show(x.len_b)).collect::<Vec<_>>().join(", "))) }
                    { p("The unit arrow's angle stops near, not at, 0: with noise, the line that fits the 12 examples closest is not exactly the true one. Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
        </section>
    }
}

const CW: f64 = 640.0;
const CH: f64 = 260.0;

fn x_of(step: usize) -> f64 {
    50.0 + step as f64 / BUDGET as f64 * (CW - 70.0)
}

/// A curve per way on a scale of powers of ten from 10^lo to 10^hi.
fn chart(ways: &[Way], seed: usize, pick: fn(&crate::model::Run) -> &Vec<f64>, (lo, hi): (f64, f64), level: f64, label: &str) -> Html {
    let y_of = |d: f64| 20.0 + (hi - d.max(1e-16).log10().clamp(lo, hi)) / (hi - lo) * (CH - 50.0);
    let lines = ways.iter().enumerate().map(|(m, w)| {
        let pts: Vec<String> = pick(&w.runs[seed]).iter().enumerate().map(|(k, d)| format!("{:.1},{:.1}", x_of(k), y_of(*d))).collect();
        html! { <polyline points={pts.join(" ")} fill="none" stroke={COLORS[m]} stroke-width="2" stroke-dasharray={DASHES[m]} /> }
    });
    let ticks: Vec<i32> = ((lo as i32)..=(hi as i32)).collect();
    html! {
        <svg viewBox={format!("0 0 {CW} {CH}")} role="img" aria-label={label.to_string()} style="width:100%;height:auto">
            <line x1="50" y1={format!("{:.1}", y_of(level))} x2={format!("{:.1}", CW - 20.0)} y2={format!("{:.1}", y_of(level))} stroke="#ced4da" stroke-dasharray="4 4" />
            { for ticks.iter().map(|t| html! { <text x="6" y={format!("{:.1}", y_of(10f64.powi(*t)) + 4.0)} font-size="11">{ format!("1e{t}") }</text> }) }
            { for [0usize, 100, 200, 300, 400].iter().map(|s| html! { <text x={format!("{:.1}", x_of(*s) - 8.0)} y={format!("{:.1}", CH - 12.0)} font-size="11">{ format!("{s}") }</text> }) }
            { for lines }
        </svg>
    }
}

#[derive(Properties, PartialEq)]
struct RunsProps {
    ways: Rc<Vec<Way>>,
    f: Rc<First>,
}

#[function_component(Runs)]
fn runs(props: &RunsProps) -> Html {
    let ways = &props.ways;
    let f = &props.f;
    let choice = use_state(|| (0usize, None::<usize>));
    let (s, before) = (choice.0, choice.1);
    let pick_seed = { let c = choice.clone(); Callback::from(move |k: usize| c.set((k, Some(c.0)))) };
    let seed_names: Vec<String> = (1..=SEEDS).map(|k| format!("start {k}")).collect();
    let change = match before {
        Some(b) if b != s && ways.len() > 4 => format!(
            "From start {} to start {}: {}; {}.",
            b + 1, s + 1,
            lesson::narrate::moved("the free factors' loss at the end", ways[0].runs[b].loss[BUDGET], ways[0].runs[s].loss[BUDGET]),
            lesson::narrate::moved("the Grassmann step's distance from U* at the end", ways[4].runs[b].miss[BUDGET], ways[4].runs[s].miss[BUDGET])
        ),
        _ => "Choose a start; the sentence here then says how the free factors' loss and the Grassmann step's distance moved.".to_string(),
    };
    let rows: Vec<(&str, Vec<Cell>)> = ways.iter().enumerate().map(|(m, w)| {
        let r = &w.runs[s];
        (WAYS[m], vec![
            Cell::measured(show(r.loss[BUDGET])),
            Cell::measured(show(r.held)),
            Cell::measured(show(r.miss[BUDGET])),
            Cell::measured(show(r.fit_miss)),
            Cell::measured(format!("{} to {}", show(r.balance0), show(r.balance))),
            Cell::measured(format!("{} and {}", show(r.norm_b), show(r.norm_a))),
            Cell::measured(show(r.off)),
            Cell::measured(format!("{}", r.rank[BUDGET])),
        ])
    }).collect();
    html! {
        <section class="space" id="runs">
            <h2>{ "Eight ways, five starts" }</h2>
            { p("For the chosen start, the loss trained on by step (the dashed gray line is the fit's loss, the least any update of rank 2 has on these examples), and the distance from the true plane U* to each way's column space (the dashed gray line is the fit's own distance from U*). Both on scales of powers of ten.") }
            { buttons("the start", &seed_names, s, pick_seed) }
            <figure class="flat" style="max-width:none;margin:0">
                { chart(ways, s, |r| &r.loss, (-2.0, 1.0), f.loss_fit, &format!("the loss by step for each way run so far, start {}", s + 1)) }
                <figcaption>{ format!("Start {}: the loss trained on by step (across: the step, 0 to 400; up: the loss, 1e1 down to 1e-2).", s + 1) }{ mark(true) }</figcaption>
            </figure>
            <figure class="flat" style="max-width:none;margin:0">
                { chart(ways, s, |r| &r.miss, (-3.0, 1.0), f.fit_miss, &format!("the distance from the true plane by step for each way run so far, start {}", s + 1)) }
                <figcaption>{ format!("Start {}: the distance from U* to the column space by step (up: 1e1 down to 1e-3; the control's, 0 up to rounding, is drawn at the bottom).", s + 1) }{ mark(true) }</figcaption>
            </figure>
            <p class="note">{ for WAYS.iter().enumerate().take(ways.len()).map(|(m, n)| html! { <span style={format!("color:{}", COLORS[m])}>{ format!("{n}{}. ", if DASHES[m].is_empty() { "" } else { " (dashed)" }) }</span> }) }</p>
            { p("Curves that lie on one another are the ways that end at the same place: the dashed ones were drawn so the solid ones beneath still show. A distance below the fit's own, for a rank of 4, is not nearer: the column space has 4 dimensions there, and U*'s plane can lie closer to a larger space.") }
            <p class="prose" role="status">{ change }</p>
            { comparison(&["loss at the end", "held-out loss", "distance from U*", "distance from the fit's plane", "balance, start to end", "|B| and |A|", "|B'B - I|", "rank at the end"], &rows, &[
                format!("The fit's loss is {} and its plane lies {} from U*; 1000 random planes lie {} from U* on average.", show(f.loss_fit), show(f.fit_miss), show(f.chance.0)),
            ]) }
        </section>
    }
}

fn analysis(f: &First, ways: &[Way]) -> Html {
    if ways.len() < WAYS.len() {
        return html! { <p class="notice" role="status">{ format!("{} of 8 ways run; the record of all eight follows when the last is done.", ways.len()) }</p> };
    }
    let s: Vec<&crate::model::Summary> = ways.iter().map(|w| &w.summary).collect();
    let rows: Vec<(&str, Vec<Cell>)> = WAYS.iter().enumerate().map(|(m, n)| {
        let x = s[m];
        (*n, vec![
            Cell::measured(show(x.loss)),
            Cell::measured(show(x.held)),
            Cell::measured(span(x.miss.0, x.miss.1, show)),
            Cell::measured(show(x.fit_miss)),
            Cell::measured(span(x.steps.0, x.steps.1, steps)),
            Cell::measured(format!("start {}; end {}", span(x.balance0.0, x.balance0.1, show), span(x.balance.0, x.balance.1, show))),
            Cell::measured(show(x.off)),
            Cell::measured(span(x.rank.0, x.rank.1, |r| format!("{r}"))),
            Cell::analytical(format!("{} ({} free, {} solved)", f.counts[0][m], f.counts[1][m], f.counts[2][m])),
        ])
    }).collect();
    let sentences = vec![
        format!("Free factors, the Stiefel basis and the Grassmann step ended at mean losses of {}, {} and {}, the fit's being {}; their column spaces lay at most {}, {} and {} from the fit's plane, and {}, {} and {} from U*, where the fit's plane lies {} from it. The gauge-changed free start lay at most {} from the fit's plane: at 400 steps it had not come all the way.",
            show(s[0].loss), show(s[3].loss), show(s[4].loss), show(f.loss_fit), show(s[0].fit_miss), show(s[3].fit_miss), show(s[4].fit_miss),
            span(s[0].miss.0, s[0].miss.1, show), span(s[3].miss.0, s[3].miss.1, show), span(s[4].miss.0, s[4].miss.1, show), show(f.fit_miss), show(s[1].fit_miss)),
        format!("Their factors differ: the balance ended at {} for free factors, {} for the gauge-changed free start and {} for the Stiefel basis; |B'B - I| at {}, {} and {}.",
            span(s[0].balance.0, s[0].balance.1, show), span(s[1].balance.0, s[1].balance.1, show), span(s[3].balance.0, s[3].balance.1, show), show(s[0].off), show(s[1].off), show(s[3].off)),
        format!("The free starts began at balances of {} and {} and ended at {} and {}; the gauge-changed start came within 0.1% of the fit's loss in {} steps against {}, and its update ended at most {} from the fit's update (the size of their difference), against {} for the first free start.",
            span(s[0].balance0.0, s[0].balance0.1, show), span(s[1].balance0.0, s[1].balance0.1, show), span(s[0].balance.0, s[0].balance.1, show), span(s[1].balance.0, s[1].balance.1, show),
            span(s[1].steps.0, s[1].steps.1, steps), span(s[0].steps.0, s[0].steps.1, steps), show(s[1].gap), show(s[0].gap)),
        format!("Steps to 0.1% of the fit's loss: the Grassmann step {}, free factors {}, the Stiefel basis {}, the rank that grows {}.",
            span(s[4].steps.0, s[4].steps.1, steps), span(s[0].steps.0, s[0].steps.1, steps), span(s[3].steps.0, s[3].steps.1, steps), span(s[5].steps.0, s[5].steps.1, steps)),
        format!("The fixed random column space ended at a mean loss of {} ({} held out), its plane {} to {} from U*: the loss its plane allows, as on start 1, where it ended at the loss of the worked step's U0 with its coefficients solved. The reference, U* itself fixed, at {} ({} held out).",
            show(s[2].loss), show(s[2].held), show(s[2].miss.0), show(s[2].miss.1), show(s[7].loss), show(s[7].held)),
        format!("The rank that grows ended at rank {} with the threshold 0.25 and {} with 0.01: there the loss trained on fell to {} and the held-out loss rose to {}, against {} and {} at rank 2.",
            span(s[5].rank.0, s[5].rank.1, |r| format!("{r}")), span(s[6].rank.0, s[6].rank.1, |r| format!("{r}")), show(s[6].loss), show(s[6].held), show(s[5].loss), show(s[5].held)),
    ];
    let sentences = {
        let mut v = sentences;
        v.push("Numbers trained (analytical): the first is the numbers each way holds and steps, then how many of them are free to change and how many are solved. Free factors hold 32, of which 4 are the gauge and change nothing the model computes. The Grassmann step holds the plane's 16 numbers, whose plane has 12 degrees of freedom, and solves 16 coefficients. The rank that grows is counted at rank 2; at rank 4 it would step 16 and solve 32.".to_string());
        v
    };
    let measures = ["mean loss at the end", "mean held-out loss", "distance from U*", "most from the fit's plane", "steps to 0.1% of the fit's loss", "balance, start to end", "most |B'B - I|", "rank at the end", "numbers trained"];
    html! { <>
        { comparison(&measures, &rows, &sentences) }
        { for text::ANALYSIS.iter().map(|x| p(x)) }
    </> }
}

fn library_asides() -> Html {
    let own = |name: &str, purpose: &str, reading: &str| match definition("Manifold", name) {
        Some(d) => own_function("mf:", &d, p(purpose), html! { <p>{ reading.to_string() }</p> }),
        None => html! {},
    };
    html! { <>
        { own("s_tiefelTangent", "The part of the gradient tangent to the Stiefel manifold, the Stiefel basis's direction.", "G less Y times the symmetric part of Y'G.") }
        { own("s_tiefelRetract", "The QR retraction: back to orthonormal columns after the step.", "Add the step, then Gram-Schmidt.") }
        { own("g_rassmannTangent", "The gradient's horizontal part, the direction the Grassmann step takes.", "G less Y times Y'G: what of G does not lie in the plane.") }
        { own("g_rassmannStep", "The exponential map: the step along the geodesic of the Grassmann manifold.", "The thin SVD of the step, the cosines and sines of its singular values, the columns orthonormalized again.") }
        { own("g_rassmannProject", "An orthonormal basis of a matrix's columns: how a free B's column space is measured.", "Gram-Schmidt on the columns in order.") }
    </> }
}

/// The page: part 2 when opened at ?part=2, part 1 otherwise.
#[function_component(App)]
pub fn app() -> Html {
    match lesson::link::param("part").as_deref() {
        Some("2") => html! { <crate::part2::Part2 /> },
        _ => html! { <Part1 /> },
    }
}

#[function_component(Part1)]
fn part1() -> Html {
    let base = use_memo((), |_| first().map(Rc::new));
    // Each way runs after the page is drawn, the next after the one
    // before, so the reader has the frames and each finished way while
    // the others run.
    let runs = use_state(Vec::<Result<Way, String>>::new);
    {
        let runs = runs.clone();
        let n = runs.len();
        let ok = runs.iter().all(|r| r.is_ok()) && base.is_ok();
        use_effect_with(n, move |_| {
            let timer = (ok && n < WAYS.len()).then(|| {
                let runs = runs.clone();
                Timeout::new(60, move || {
                    let mut v = (*runs).clone();
                    v.push(way(n + 1));
                    runs.set(v);
                })
            });
            move || drop(timer)
        });
    }
    let done: Vec<Way> = runs.iter().filter_map(|r| r.as_ref().ok().cloned()).collect();
    let failed = runs.iter().find_map(|r| r.as_ref().err().cloned());
    let src = first_program();
    let tail = way_program(1)[crate::model::core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{tail}"));
    let status = match (&failed, done.len()) {
        (Some(e), _) => format!("X_eTaL stopped: {e}"),
        (None, n) if n == WAYS.len() => "All 8 ways run.".to_string(),
        (None, n) => format!("{n} of 8 ways run; X_eTaL is running the next (each way is 5 runs of 400 steps)."),
    };
    let body = match &*base {
        Err(e) => html! { <section class="panel"><p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p></section> },
        Ok(f) => html! { <>
            { worked(f) }
            <ToyView f={f.clone()} />
            <section class="panel"><p class="notice" role="status">{ status }</p></section>
            { if done.is_empty() { html! {} } else { html! { <Runs ways={Rc::new(done.clone())} f={f.clone()} /> } } }
        </> },
    };
    let after = match &*base {
        Ok(f) => analysis(f, &done),
        Err(_) => html! {},
    };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("geometric-weight-updates".into())}>
        <header>{ header("Geometric weight updates", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|s| p(s)) }
                <p class="links"><a href="?part=2">{ "Part 2: do many updates share a plane?" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Rationale, "The idea: a plane and its coefficients, not two matrices", html! { <>{ for text::RATIONALE.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|s| p(s)) }</> }) }
            { frame(INTUITION, "The intuition: an arrow and the line it lies on", html! { <>{ for text::INTUITION.iter().map(|s| p(s)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: one update, seven ways to learn it", html! { <>{ for text::MATHEMATICS.iter().map(|s| p(s)) }</> }) }
            { frame(EXPERIMENT, "The experiment: a layer whose true update is known", html! { <>{ for text::EXPERIMENT.iter().map(|s| p(s)) }</> }) }
            { frame(RUN, "The run: 40 runs of 400 steps", html! { <>{ for text::RUN.iter().map(|s| p(s)) }</> }) }
            { body }
            { frame(ANALYSIS, "The analysis: the record of every way", after) }
            { frame(EXTENSION, "Beyond this page", html! { <>{ for text::EXTENSION.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Summary, "What this page showed", html! { <>{ for text::SUMMARY.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Next, "What is next", html! { <ul>{ for text::NEXT.iter().map(|s| li(s)) }</ul> }) }
            <section class="panel">
                <h2>{ "Every idea on this page, explained simply" }</h2>
                <p class="note">{ "The same explanations the underlined words open, in one place. Open any of them." }</p>
                { index(&texts) }
            </section>
            <section class="panel code" id="code">
                <h2>{ "The code, for those who want it" }</h2>
                { for text::CODE.iter().map(|s| p(s)) }
                <h3>{ "The library functions behind the steps" }</h3>
                { library_asides() }
                <h3>{ "Every library function the program calls" }</h3>
                { functions(&src) }
                <h3>{ "The program the page runs" }</h3>
                { linker.block(&src) }
                { p("Then, for each way k (here k = 1; the page runs it again with 2 to 8):") }
                { linker.block(&tail) }
                <p class="links"><a href="../doc/demos-geometric-weight-updates-geometric-weight-updates.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}

/// A difference that may be exactly 0: said so, not as 0.0000.
fn exact(x: f64) -> String {
    if x == 0.0 { "0, exactly in the computer's arithmetic".to_string() } else { show(x) }
}
