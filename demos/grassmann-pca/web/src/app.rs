//! The page, on the shared teaching shell and turning view: the arc of
//! frames; one step worked in full; the plane in three dimensions
//! tilting toward the answer; each gap's 25 descents as curves of the
//! distance to the answer by step, with the steps each took; the record
//! as the comparison table. Presentation only: every number, point and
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

use crate::model::{first, first_program, gap, gap_program, rate, rate_program, First, Gap, Rate, BUDGET, GAPS, METHODS, RATES, SEEDS};
use crate::text;

fn show(x: f64) -> String {
    if x != 0.0 && (x.abs() < 0.00005 || x.abs() >= 1e6) {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

/// Steps to 1e-6 as read: a count, or that the budget ran out.
fn steps(n: f64) -> String {
    if n as usize > BUDGET {
        format!("over {BUDGET}")
    } else {
        format!("{n}")
    }
}

const COLORS: [&str; 5] = ["#c92a2a", "#868e96", "#2b8a3e", "#e8590c", "#1c7ed6"];
/// The repaired flat step and the exponential map are dashed: their
/// curves lie on the unrepaired step's and the QR retraction's.
const DASHES: [&str; 5] = ["", "6 5", "", "6 5", ""];
const START: &str = "#adb5bd";
const NOW: &str = "#e8590c";
const ANSWER: &str = "#1c7ed6";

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
    html! {
        <section class="space" id="worked">
            <h3>{ "Worked in full: one step by the exponential map" }{ mark(true) }</h3>
            { p("Seed 1's start on the middle gap, one step by the exponential map. Every number is printed by the program.") }
            <div class="figure">
                { matrix("Y, the start: two orthonormal columns", &w.y, 2) }
                { matrix("G = 2AY, the plain gradient", &w.gradient, 2) }
                { matrix("Y'G, the part of G inside the plane, in Y's coordinates", &w.ytg, 2) }
                { matrix("(I - Y Y') G = G - Y (Y'G), its horizontal part", &w.tangent, 2) }
                { matrix("Q, D's directions in the space (thin SVD)", &w.q, 2) }
                { matrix("V, D's directions in the plane's coordinates", &w.v, 2) }
                { matrix("Y1, after the step", &w.y1, 2) }
            </div>
            { p("Y'G is symmetric, as it must be at an orthonormal Y of this objective. One entry by hand: row 1, column 1 of the horizontal part is G's row 1, column 1 less Y's row 1 times Y'G's column 1 (the two products added).") }
            { p(&format!("The step is D = 0.1 times the horizontal part, of size |D| = {}. Its thin [SVD|svd] D = Q S V' has the two singular values s = {} and {}, whose squares add up to |D|^2, so the plane turns by those angles along the two directions Q: cos s = {} and {}, sin s = {} and {}, and Y1 = Y V cos(S) V' + Q sin(S) V' (S the diagonal of s).",
                show(w.norm_d), show(w.s[0]), show(w.s[1]), show(w.cos[0]), show(w.cos[1]), show(w.sin[0]), show(w.sin[1]))) }
            { p(&format!("The distance to the answer was {} before the step and is {} after it: it fell by less than the step's whole turn, |D|, because the step is aimed up the slope, not straight at the answer.", show(w.before), show(w.after))) }
        </section>
    }
}

fn square(c: &[[f64; 3]; 4], color: &str) -> Vec<Segment> {
    (0..4).map(|k| Segment { from: c[k], to: c[(k + 1) % 4], color: color.into(), arrow: false }).collect()
}

fn plane_scene(f: &First, k: usize) -> Scene {
    let mut segments = square(&f.truth_corners, ANSWER);
    segments.extend(square(&f.corners[0], START));
    segments.extend(square(&f.corners[k], NOW));
    segments.extend(f.planes[k].iter().map(|c| Segment { from: [0.0; 3], to: *c, color: NOW.into(), arrow: true }));
    let points = vec![Point { at: [0.0; 3], color: "#495057".into(), label: "0".into() }];
    Scene { points, segments, wires: vec![] }
}

#[derive(Properties, PartialEq)]
struct FirstProps {
    f: Rc<First>,
}

#[function_component(PlaneView)]
fn plane_view(props: &FirstProps) -> Html {
    let f = &props.f;
    let stops = [0usize, 5, 10, 15];
    let names: Vec<String> = stops.iter().map(|k| if *k == 0 { "the start".to_string() } else { format!("after {k} steps") }).collect();
    let chosen = use_state(|| 3usize);
    let before = use_state(|| None::<usize>);
    // The first view looks at the answer's plane nearly face on (its
    // normal turned toward the reader, then 17 and 14 degrees off), so
    // the squares are seen open rather than edge on.
    let angle = use_state(|| Angle { yaw: 2.5, pitch: 0.47 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let pick = { let (c, b) = (chosen.clone(), before.clone()); Callback::from(move |k: usize| { b.set(Some(*c)); c.set(k); }) };
    let k = stops[*chosen];
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let change = match *before {
        Some(b) if b != *chosen => format!("From {} to {}: {}.", names[b], names[*chosen], lesson::narrate::moved("the plane's distance to the answer", f.plane_miss[stops[b]], f.plane_miss[k])),
        _ => "Choose a step; the sentence here then says how the distance moved.".to_string(),
    };
    html! {
        <section class="space" id="plane">
            <h2>{ "The plane in three dimensions, tilting toward the answer" }</h2>
            { p("A 3 by 3 covariance (eigenvalues 3, 2 and 1, its eigenvectors a seeded rotation): blue, the plane of its two leading eigenvectors, the answer; gray, the start; orange, the plane after the chosen number of exponential-map steps at the rate 0.1, with its two orthonormal columns as arrows. Each plane is drawn as the square its two columns span.") }
            { buttons("the step shown", &names, *chosen, pick) }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={plane_scene(f, k)} angle={*angle} {turned} size={420.0}
                        label={format!("the answer's plane, the start and the plane {}, turned {yaw} degrees round and {pitch} degrees toward you", names[*chosen])} />
                    <figcaption>{ format!("The plane {}: {} from the answer. Turned {yaw} degrees round and {pitch} degrees toward you.", names[*chosen], show(f.plane_miss[k])) }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <p class="note">{ "Blue square: the answer. Gray square: the start. Orange square and arrows: the plane now and its two columns." }</p>
                    <p class="prose" role="status">{ change }</p>
                    { p(&format!("By step: {}.", f.plane_miss.iter().map(|d| show(*d)).collect::<Vec<_>>().join(", "))) }
                    { p("Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
        </section>
    }
}

const CW: f64 = 640.0;
const CH: f64 = 300.0;
const LO: f64 = -16.0;
const HI: f64 = 1.0;

fn y_of(d: f64) -> f64 {
    let l = d.max(1e-16).log10().clamp(LO, HI);
    20.0 + (HI - l) / (HI - LO) * (CH - 50.0)
}

fn x_of(step: usize) -> f64 {
    50.0 + step as f64 / BUDGET as f64 * (CW - 70.0)
}

fn chart(g: &Gap, seed: usize, label: &str) -> Html {
    let lines = (0..5).map(|m| {
        let run = g.run(m, seed);
        let pts: Vec<String> = run.dists.iter().enumerate().take_while(|(_, d)| **d >= 0.0).map(|(k, d)| format!("{:.1},{:.1}", x_of(k), y_of(*d))).collect();
        let lost = (run.lost <= BUDGET).then(|| {
            let k = run.lost.saturating_sub(1);
            let (x, y) = (x_of(k), y_of(run.dists[k]));
            html! { <text x={format!("{x:.1}")} y={format!("{:.1}", y - 6.0)} fill={COLORS[m]} font-size="12">{ "plane lost" }</text> }
        });
        html! { <>
            <polyline points={pts.join(" ")} fill="none" stroke={COLORS[m]} stroke-width="2" stroke-dasharray={DASHES[m]} />
            { for lost }
        </> }
    });
    let ticks = [0i32, -4, -8, -12, -16];
    html! {
        <svg viewBox={format!("0 0 {CW} {CH}")} role="img" aria-label={label.to_string()} style="width:100%;height:auto">
            <line x1="50" y1={format!("{:.1}", y_of(1e-6))} x2={format!("{:.1}", CW - 20.0)} y2={format!("{:.1}", y_of(1e-6))} stroke="#ced4da" stroke-dasharray="4 4" />
            { for ticks.iter().map(|t| html! { <text x="6" y={format!("{:.1}", y_of(10f64.powi(*t)) + 4.0)} font-size="11">{ format!("1e{t}") }</text> }) }
            { for [0usize, 50, 100, 150, 200].iter().map(|s| html! { <text x={format!("{:.1}", x_of(*s) - 8.0)} y={format!("{:.1}", CH - 12.0)} font-size="11">{ format!("{s}") }</text> }) }
            { for lines }
        </svg>
    }
}

#[derive(Properties, PartialEq)]
struct DescentsProps {
    gaps: Rc<Vec<Gap>>,
    chance: f64,
}

#[function_component(Descents)]
fn descents(props: &DescentsProps) -> Html {
    let gaps = &props.gaps;
    let choice = use_state(|| (0usize, 0usize, None::<(usize, usize)>));
    let (g, s, before) = (choice.0.min(gaps.len() - 1), choice.1, choice.2);
    let pick_gap = { let c = choice.clone(); Callback::from(move |k: usize| c.set((k, c.1, Some((c.0, c.1))))) };
    let pick_seed = { let c = choice.clone(); Callback::from(move |k: usize| c.set((c.0, k, Some((c.0, c.1))))) };
    let gap_names: Vec<String> = GAPS[..gaps.len()].iter().map(|n| n.to_string()).collect();
    let seed_names: Vec<String> = (1..=SEEDS).map(|k| format!("start {k}")).collect();
    let gp = &gaps[g];
    let change = match before {
        Some((bg, bs)) if (bg, bs) != (g, s) && bg < gaps.len() => format!(
            "From the {}, start {} to the {}, start {}: {}; {}.",
            GAPS[bg], bs + 1, GAPS[g], s + 1,
            lesson::narrate::count("the exponential map's steps to 1e-6", gaps[bg].run(3, bs).reached, gp.run(3, s).reached, None),
            lesson::narrate::count("conjugate gradient's", gaps[bg].run(4, bs).reached, gp.run(4, s).reached, None)
        ),
        _ => "Choose a gap and a start; the sentence here then says how the steps to 1e-6 moved (a count of 201 here, over 200 in the table, means the budget of 200 ran out).".to_string(),
    };
    let rows: Vec<(&str, Vec<Cell>)> = METHODS.iter().enumerate().map(|(m, n)| {
        let r = gp.run(m, s);
        (*n, vec![
            Cell::measured(steps(r.reached as f64)),
            if r.dists[BUDGET] < 0.0 { Cell::measured("lost") } else { Cell::measured(show(r.dists[BUDGET])) },
            Cell::measured(show(r.off)),
            Cell::measured(if r.lost <= BUDGET { format!("at step {}", r.lost) } else { "no".to_string() }),
        ])
    }).collect();
    html! {
        <section class="space" id="descents">
            <h2>{ "Five methods, three gaps, five starts" }</h2>
            { p("The distance from each method's plane to the answer, by step, on a scale of powers of ten (the dashed line is 1e-6, where a run counts as arrived). A curve that stops with the words plane lost is the flat step's: its two columns closed up until the plane they span could no longer be read.") }
            { buttons("the gap", &gap_names, g, pick_gap) }
            { buttons("the start", &seed_names, s, pick_seed) }
            <figure class="flat" style="max-width:none;margin:0">
                { chart(gp, s, &format!("the distance to the answer by step for the five methods, {}, start {}", GAPS[g], s + 1)) }
                <figcaption>{ format!("{}, start {}: the distance to the answer by step (across: the step, 0 to 200; up: the distance, 1e1 down to 1e-16).", GAPS[g], s + 1) }{ mark(true) }</figcaption>
            </figure>
            <p class="note">{ for METHODS.iter().enumerate().map(|(m, n)| html! { <span style={format!("color:{}", COLORS[m])}>{ format!("{n}{}. ", if DASHES[m].is_empty() { "" } else { " (dashed)" }) }</span> }) }</p>
            { p("The dashed curves lie on the solid ones below them: the repaired flat step's plane is the unrepaired one's until that one is lost (both multiply Y by the same I + 2 lr A, and Gram-Schmidt does not change the plane the columns span), and the exponential map's is the QR retraction's within the width of a line.") }
            <p class="prose" role="status">{ change }</p>
            { comparison(&["steps to 1e-6", "distance after 200 steps", "|Y'Y - I| at the end", "plane lost"], &rows, &[
                format!("This start began {} from the answer; 1000 random planes lie {} from it on average.", show(gp.run(0, s).dists[0]), show(props.chance)),
            ]) }
        </section>
    }
}

/// Multiplies to 1e-6, the fewest to the most over the starts.
fn work(g: &Gap, m: usize) -> String {
    let (lo, hi) = (g.work[m], g.work[5 + m]);
    match (lo < 0.0, hi < 0.0) {
        (true, _) => "no start arrived".to_string(),
        (false, true) => format!("{} (not every start arrived)", lesson::arithmetic::commas(lo as usize)),
        _ => format!("{} to {}", lesson::arithmetic::commas(lo as usize), lesson::arithmetic::commas(hi as usize)),
    }
}

/// The rate tried per method on the middle gap: the repaired flat step
/// and the QR retraction at 0.05, 0.1 (the gaps' runs), 0.2 and 0.4.
fn rate_table(middle: &Gap, rates: &[Rate]) -> Html {
    if rates.len() < RATES.len() {
        return html! { <p class="notice" role="status">{ format!("{} of 3 more rates run on the middle gap; the table follows when the last is done.", rates.len()) }</p> };
    }
    let span = |lo: f64, hi: f64| if lo == hi { steps(lo) } else { format!("{} to {}", steps(lo), steps(hi)) };
    // Columns in rate order: 0.05, 0.1, 0.2, 0.4; summary = fewest (repaired, QR), most (repaired, QR).
    let cell = |k: usize, m: usize| -> String {
        match k {
            1 => span(middle.fewest[1 + m], middle.most[1 + m]),
            _ => {
                let r = &rates[if k == 0 { 0 } else { k - 1 }];
                span(r.summary[m], r.summary[2 + m])
            }
        }
    };
    let rows: Vec<(&str, Vec<Cell>)> = [(METHODS[1], 0usize), (METHODS[2], 1)].iter().map(|(n, m)| (*n, (0..4).map(|k| Cell::measured(cell(k, *m))).collect())).collect();
    let sentences = vec![
        format!("At 0.4 the repaired flat step took {}, its fewest of the four rates; the QR retraction took {} there, and {} at 0.2.", cell(3, 0), cell(3, 1), cell(2, 1)),
        "So with each method at the rate that suits it on this grid, the step held to the manifold still took fewer steps on the middle gap; the grid is four rates and one gap, not a search.".to_string(),
    ];
    html! { <>
        <h3>{ "The rate tried per method, middle gap" }</h3>
        { p("The same rate is not the same step, so the repaired flat step and the QR retraction were run again on the middle gap at three more rates, five starts each: steps to 1e-6 (over 200: the budget ran out).") }
        { comparison(&["rate 0.05", "rate 0.1", "rate 0.2", "rate 0.4"], &rows, &sentences) }
    </> }
}

fn analysis(f: &First, gaps: &[Gap], rates: &[Rate]) -> Html {
    if gaps.len() < GAPS.len() {
        return html! { <p class="notice" role="status">{ format!("{} of 3 gaps run; the record of all three follows when the last is done.", gaps.len()) }</p> };
    }
    let range = |g: &Gap, m: usize| if g.fewest[m] == g.most[m] { steps(g.fewest[m]) } else { format!("{} to {}", steps(g.fewest[m]), steps(g.most[m])) };
    let rows: Vec<(&str, Vec<Cell>)> = METHODS.iter().enumerate().map(|(m, n)| {
        let mut cells: Vec<Cell> = gaps.iter().map(|g| Cell::measured(range(g, m))).collect();
        cells.push(Cell::measured(show(gaps[1].worst_off[m])));
        cells.push(Cell::measured(format!("{} of 5", gaps[1].lost_seeds[m])));
        (*n, cells)
    }).collect();
    let [narrow, middle, wide] = [&gaps[0], &gaps[1], &gaps[2]];
    let sentences = vec![
        format!("Conjugate gradient came within 1e-6 in {} steps on the narrow gap, {} on the middle and {} on the wide; the exponential map in {}, {} and {}.", range(narrow, 4), range(middle, 4), range(wide, 4), range(narrow, 3), range(middle, 3), range(wide, 3)),
        format!("The exponential map and the QR retraction differed by at most {}, {} and {} steps on any start (narrow, middle, wide).", narrow.retract_vs_exp, middle.retract_vs_exp, wide.retract_vs_exp),
        format!("The flat step repaired took {}, {} and {} steps at the same rate, against the QR retraction's {}, {} and {}.", range(narrow, 1), range(middle, 1), range(wide, 1), range(narrow, 2), range(middle, 2), range(wide, 2)),
        format!("The flat step with no repair lost its plane on {}, {} and {} of the 5 starts, its |Y'Y - I| reaching {}; on the middle and wide gaps it came within 1e-6 first ({} and {} steps), on the narrow gap it did not.", narrow.lost_seeds[0], middle.lost_seeds[0], wide.lost_seeds[0], show(middle.worst_off[0]), range(middle, 0), range(wide, 0)),
        format!("Random planes lie {} from the answer on average and {} at the nearest of 1000: every distance above is read against those.", show(f.chance.0), show(f.chance.1)),
    ];
    let cost_rows: Vec<(&str, Vec<Cell>)> = METHODS.iter().enumerate().map(|(m, n)| {
        (*n, vec![
            Cell::analytical(lesson::arithmetic::commas(f.costs[m] as usize)),
            Cell::measured(work(narrow, m)),
            Cell::measured(work(middle, m)),
            Cell::measured(work(wide, m)),
        ])
    }).collect();
    let cost_sentences = vec![
        format!("Counted in multiplies, conjugate gradient's few steps cost more: {} a step against the QR retraction's {}, so on the middle gap it spent {} to arrive against the QR retraction's {} (the counts are analytical, read off the code; the steps are measured).", lesson::arithmetic::commas(f.costs[4] as usize), lesson::arithmetic::commas(f.costs[2] as usize), work(middle, 4), work(middle, 2)),
    ];
    let measures = ["narrow gap: steps", "middle gap: steps", "wide gap: steps", "largest |Y'Y - I|, middle gap", "plane lost, middle gap"];
    html! { <>
        { comparison(&measures, &rows, &sentences) }
        <h3>{ "What the steps cost" }</h3>
        { p("The multiplies of one step (analytical, counted from the code), and the multiplies spent to come within 1e-6: the measured steps times that count, the fewest to the most over the five starts.") }
        { comparison(&["multiplies per step", "to 1e-6, narrow gap", "to 1e-6, middle gap", "to 1e-6, wide gap"], &cost_rows, &cost_sentences) }
        { rate_table(middle, rates) }
        { for text::ANALYSIS.iter().map(|s| p(s)) }
    </> }
}

fn library_asides() -> Html {
    let own = |name: &str, purpose: &str, reading: &str| match definition("Manifold", name) {
        Some(d) => own_function("mf:", &d, p(purpose), html! { <p>{ reading.to_string() }</p> }),
        None => html! {},
    };
    html! { <>
        { own("g_rassmannTangent", "The gradient's horizontal part, the direction every Riemannian step takes.", "G less Y times Y'G: what of G does not lie in the plane.") }
        { own("g_rassmannStep", "The exponential map: the exact step along the geodesic.", "The thin SVD of the step, the cosines and sines of its singular values, the columns orthonormalized again.") }
        { own("g_rassmannRetract", "The QR retraction: the cheap step.", "Add the step, then Gram-Schmidt.") }
        { own("g_rassmannTransport", "Parallel transport, which conjugate gradient needs to carry its last direction.", "Edelman et al. equation 68, from the thin SVD of the direction moved along.") }
        { own("g_rassmannAngles", "The principal angles, the measure of every distance on the page.", "Each angle from its cosine and its sine, so a small angle keeps its digits.") }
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
    // Each gap runs after the page is drawn, the next after the one
    // before, so the reader has the frames and each finished gap while
    // the others run.
    // Then the three more rates of the sweep, the same way.
    let runs = use_state(Vec::<Result<Gap, String>>::new);
    let rates = use_state(Vec::<Result<Rate, String>>::new);
    {
        let (runs, rates) = (runs.clone(), rates.clone());
        let (n, k) = (runs.len(), rates.len());
        let ok = runs.iter().all(|r| r.is_ok()) && rates.iter().all(|r| r.is_ok());
        use_effect_with((n, k), move |_| {
            let timer = ok.then(|| {
                if n < GAPS.len() {
                    let runs = runs.clone();
                    Some(Timeout::new(60, move || {
                        let mut v = (*runs).clone();
                        v.push(gap(n + 1));
                        runs.set(v);
                    }))
                } else if k < RATES.len() {
                    let rates = rates.clone();
                    Some(Timeout::new(60, move || {
                        let mut v = (*rates).clone();
                        v.push(rate(k + 1));
                        rates.set(v);
                    }))
                } else {
                    None
                }
            }).flatten();
            move || drop(timer)
        });
    }
    let swept: Vec<Rate> = rates.iter().filter_map(|r| r.as_ref().ok().cloned()).collect();
    let done: Vec<Gap> = runs.iter().filter_map(|r| r.as_ref().ok().cloned()).collect();
    let failed = runs.iter().find_map(|r| r.as_ref().err().cloned()).or_else(|| rates.iter().find_map(|r| r.as_ref().err().cloned()));
    // The code the page runs: the core and what it reads back first,
    // then the lines it adds for each gap (the same for all three).
    let src = first_program();
    let tail = gap_program(1)[crate::model::core().len()..].to_string();
    let rate_tail = rate_program(1)[crate::model::core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{tail}{rate_tail}"));
    let status = match (&failed, done.len()) {
        (Some(e), _) => format!("X_eTaL stopped: {e}"),
        (None, n) if n == GAPS.len() && swept.len() == RATES.len() => "All 3 gaps run, and the 3 more rates.".to_string(),
        (None, n) if n == GAPS.len() => format!("All 3 gaps run; {} of 3 more rates on the middle gap run, X_eTaL is running the next.", swept.len()),
        (None, n) => format!("{n} of 3 gaps run; X_eTaL is running the next (each gap is 25 descents of 200 steps)."),
    };
    let body = match &*base {
        Err(e) => html! { <section class="panel"><p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p></section> },
        Ok(f) => html! { <>
            { worked(f) }
            <PlaneView f={f.clone()} />
            <section class="panel"><p class="notice" role="status">{ status }</p></section>
            { if done.is_empty() { html! {} } else { html! { <Descents gaps={Rc::new(done.clone())} chance={f.chance.0} /> } } }
        </> },
    };
    let after = match &*base {
        Ok(f) => analysis(f, &done, &swept),
        Err(_) => html! {},
    };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("grassmann-pca".into())}>
        <header>{ header("PCA as descent on the Grassmann manifold", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|s| p(s)) }
                <p class="links"><a href="?part=2">{ "Part 2: the same plane learned from noisy samples" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Rationale, "The idea: step on the plane, not on its arrows", html! { <>{ for text::RATIONALE.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|s| p(s)) }</> }) }
            { frame(INTUITION, "The intuition: a sheet of glass, tilting", html! { <>{ for text::INTUITION.iter().map(|s| p(s)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: the gradient's horizontal part, and five ways to step", html! { <>{ for text::MATHEMATICS.iter().map(|s| p(s)) }</> }) }
            { frame(EXPERIMENT, "The experiment: a covariance whose answer is known", html! { <>{ for text::EXPERIMENT.iter().map(|s| p(s)) }</> }) }
            { frame(RUN, "The run: 75 climbs of up to 200 steps", html! { <>{ for text::RUN.iter().map(|s| p(s)) }</> }) }
            { body }
            { frame(ANALYSIS, "The analysis: the record of every climb", after) }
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
                { p("Then, for each gap g (here g = 1; the page runs it again with 2 and 3):") }
                { linker.block(&tail) }
                { p("Then, for each rate k of the sweep (here k = 1; the page runs it again with 2 and 3):") }
                { linker.block(&rate_tail) }
                <p class="links"><a href="../doc/demos-grassmann-pca-grassmann-pca.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
