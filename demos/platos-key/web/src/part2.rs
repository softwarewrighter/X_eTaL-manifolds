//! Part 2's page, on the shared teaching shell and turning view: the
//! arc of frames; each seed's run (seed 1 first, the others one after
//! another, each its own X_eTaL run in the browser); the training read
//! back and checked; the grid of facts against maps; the keys of both
//! networks in one view; the rank sweep; the keys compared with no map
//! (mutual neighbors, principal angles); the record over the seeds as
//! the comparison tables. Presentation only: every number and point is
//! one X_eTaL printed.

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use lesson::explain::definition;
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, functions, mark, own_function, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::app::{DOCUMENT, POST};
use crate::text2 as text;
use crate::transfer::{pooled, program, run, SeedRun, ROWS, SEEDS, SPLITS};

const RECIPIENT: &str = "#1c7ed6";
const LANDED: &str = "#e8590c";
const MISS: &str = "#c92a2a";
const DONOR: &str = "#2b8a3e";
const FADED: &str = "#ced4da";
const RANDOM: &str = "#868e96";

fn show(x: f64) -> String {
    if x != 0.0 && x.abs() < 0.00005 {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

/// A count of hits: whole for a map, to two places for a control's mean.
fn hits(x: f64) -> String {
    if x.fract() == 0.0 {
        format!("{}", x as i64)
    } else {
        format!("{x:.2}")
    }
}

fn share(h: f64, count: usize) -> String {
    if count == 0 {
        "undefined (count 0)".to_string()
    } else {
        format!("{} / {} = {:.3}", hits(h), count, h / count as f64)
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

/// Both networks' loss by step, on a logarithmic scale.
fn training(s: &SeedRun) -> Html {
    let (w, h) = (520.0, 220.0);
    let all: Vec<f64> = s.loss_a.iter().chain(&s.loss_b).copied().collect();
    let lo = all.iter().cloned().fold(f64::INFINITY, f64::min).log10().floor();
    let hi = all.iter().cloned().fold(0.0, f64::max).log10().ceil();
    let n = s.loss_a.len() - 1;
    let at = |i: usize, l: f64| (50.0 + (w - 70.0) * i as f64 / n as f64, 10.0 + (h - 40.0) * (hi - l.log10()) / (hi - lo));
    let line = |v: &[f64]| v.iter().enumerate().map(|(i, l)| { let (x, y) = at(i, *l); format!("{x:.1},{y:.1}") }).collect::<Vec<_>>().join(" ");
    let pre = &s.preset;
    html! {
        <section class="space" id="training">
            <h2>{ format!("Seed {}: the two networks trained", s.seed) }</h2>
            <div class="figure">
                <figure class="flat">
                    <svg viewBox={format!("0 0 {w} {h}")} role="img" aria-label={format!("the loss of both networks by step, seed {}, on a logarithmic scale", s.seed)}>
                        { for ((lo as i32)..=(hi as i32)).map(|e| { let (_, y) = at(0, 10f64.powi(e)); html! { <g>
                            <line class="wire" x1="50" y1={format!("{y:.1}")} x2={format!("{:.1}", w - 20.0)} y2={format!("{y:.1}")} />
                            <text class="lbl" x="5" y={format!("{:.1}", y + 4.0)}>{ format!("1e{e}") }</text>
                        </g> } }) }
                        <polyline points={line(&s.loss_a)} fill="none" stroke={DONOR} stroke-width="2" />
                        <polyline points={line(&s.loss_b)} fill="none" stroke={RECIPIENT} stroke-width="2" />
                        <text class="lbl" x="50" y={format!("{:.1}", h - 8.0)}>{ "step 0" }</text>
                        <text class="lbl" x={format!("{:.1}", w - 80.0)} y={format!("{:.1}", h - 8.0)}>{ format!("step {n}") }</text>
                    </svg>
                    <figcaption>{ "The mean cross-entropy before each step and after the last; green the donor (width 10), blue the recipient (width 12); a logarithmic scale, each gray line ten times the one below." }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <table class="numbers">
                        <tr><td>{ "the donor's accuracy on the 24 facts" }</td><td>{ show(s.accuracy[0]) }</td></tr>
                        <tr><td>{ "the recipient's" }</td><td>{ show(s.accuracy[1]) }</td></tr>
                        <tr><td>{ "the loss at the end, donor and recipient" }</td><td>{ format!("{}, {}", show(s.loss_a[n]), show(s.loss_b[n])) }</td></tr>
                        <tr><td>{ format!("the first {} steps trained again here, largest difference from the record", pre.page_epochs) }</td><td>{ show(s.page_gap) }</td></tr>
                        <tr><td>{ "the step's gradient against central differences, largest difference" }</td><td>{ show(s.gradient_gap) }</td></tr>
                    </table>
                    { p("A difference of 0 says the record is this program's own training; the gradient check says the step descends the loss it reports (weight decay included).") }
                </figure>
            </div>
        </section>
    }
}

/// The grid of held-out facts against maps and controls.
fn grid(s: &SeedRun, split: usize) -> Html {
    let t = &s.trials[split];
    let cell = 34.0;
    let left = 300.0;
    let w = left + cell * t.probe.len() as f64 + 10.0;
    let h = 40.0 + cell * ROWS.len() as f64;
    html! {
        <figure class="flat">
            <svg viewBox={format!("0 0 {w} {h}")} role="img" aria-label={format!("seed {}, {}: which held-out facts each map and control gave back", s.seed, SPLITS[split])}>
                { for t.probe.iter().enumerate().map(|(j, f)| html! { <text class="lbl" x={format!("{:.1}", left + cell * j as f64 + 8.0)} y="24">{ format!("{f}") }</text> }) }
                { for ROWS.iter().enumerate().map(|(r, name)| html! { <g>
                    <text class="lbl" x="0" y={format!("{:.1}", 40.0 + cell * r as f64 + 22.0)}>{ name.to_string() }</text>
                    { for (0..t.probe.len()).map(|j| {
                        let v = t.hits[r][j];
                        let (fill, opacity) = if !t.eligible[j] { (FADED, 1.0) } else if v > 0.0 { (LANDED, v.max(0.2)) } else { ("#ffffff", 1.0) };
                        html! { <g>
                            <rect x={format!("{:.1}", left + cell * j as f64)} y={format!("{:.1}", 40.0 + cell * r as f64)} width={format!("{:.1}", cell - 4.0)} height={format!("{:.1}", cell - 4.0)} fill={fill} fill-opacity={format!("{opacity:.2}")} stroke="#495057" />
                            if t.eligible[j] && v > 0.0 && v < 1.0 { <text class="lbl" x={format!("{:.1}", left + cell * j as f64 + 3.0)} y={format!("{:.1}", 40.0 + cell * r as f64 + 20.0)}>{ format!("{v:.1}") }</text> }
                        </g> }
                    }) }
                </g> }) }
            </svg>
            <figcaption>{ format!("Seed {}, {}. Columns: the held-out facts. Orange: the recipient answered the fact right through that row's key; for a control, the share of its 5 draws that did, written in the square. White: wrong. Gray: the fact does not count (the recipient answered it wrong before the damage, or right after it).", s.seed, SPLITS[split]) }{ mark(true) }</figcaption>
        </figure>
    }
}

fn view_scene(s: &SeedRun) -> Scene {
    let fit1 = &s.trials[0];
    let mut points: Vec<Point> = s.view_b.iter().enumerate().map(|(i, q)| Point { at: *q, color: if fit1.probe.contains(&(i + 1)) { RECIPIENT.into() } else { FADED.into() }, label: if fit1.probe.contains(&(i + 1)) { format!("{}", i + 1) } else { String::new() } }).collect();
    points.extend(s.view_a.iter().map(|q| Point { at: *q, color: LANDED.into(), label: String::new() }));
    let segments = s.view_a.iter().zip(&s.view_b).map(|(a, b)| Segment { from: *a, to: *b, color: MISS.into(), arrow: false }).collect();
    Scene { points, segments, wires: vec![] }
}

/// The flat reading view: the first two of the three directions.
fn view_flat(s: &SeedRun) -> Html {
    let all: Vec<[f64; 3]> = s.view_a.iter().chain(&s.view_b).copied().collect();
    let r = all.iter().map(|q| q[0].abs().max(q[1].abs())).fold(0.0, f64::max) * 1.1;
    let size = 300.0;
    let at = |q: &[f64; 3]| (size / 2.0 + size / 2.0 * q[0] / r, size / 2.0 - size / 2.0 * q[1] / r);
    html! {
        <svg viewBox={format!("0 0 {size} {size}")} role="img" aria-label="the same keys flat, the first two principal directions">
            { for s.view_a.iter().zip(&s.view_b).map(|(a, b)| { let (x1, y1) = at(a); let (x2, y2) = at(b); html! { <line x1={format!("{x1:.1}")} y1={format!("{y1:.1}")} x2={format!("{x2:.1}")} y2={format!("{y2:.1}")} stroke={MISS} /> } }) }
            { for s.view_b.iter().map(|q| { let (x, y) = at(q); html! { <circle cx={format!("{x:.1}")} cy={format!("{y:.1}")} r="4" fill={RECIPIENT} /> } }) }
            { for s.view_a.iter().map(|q| { let (x, y) = at(q); html! { <circle cx={format!("{x:.1}")} cy={format!("{y:.1}")} r="3" fill={LANDED} /> } }) }
        </svg>
    }
}

fn sweep(s: &SeedRun, split: usize) -> Html {
    let t = &s.trials[split];
    let h = 160.0;
    let bw = 36.0;
    let top = (t.count as f64).max(1.0);
    let n = t.sweep.len();
    html! {
        <div class="figure">
            <figure class="flat">
                <svg viewBox={format!("0 0 {} {}", n as f64 * bw + 60.0, h + 50.0)} role="img" aria-label={format!("seed {}, {}: hits of the rotation in the top k components, k from 1 to {n}", s.seed, SPLITS[split])}>
                    { for t.sweep.iter().enumerate().map(|(k, v)| { let x = 40.0 + k as f64 * bw; let hh = h * v / top; html! { <g>
                        <rect x={format!("{x:.1}")} y={format!("{:.1}", 10.0 + h - hh)} width={format!("{:.1}", bw * 0.8)} height={format!("{hh:.1}")} fill={LANDED} />
                        <text class="lbl" x={format!("{:.1}", x + 4.0)} y={format!("{:.1}", h + 30.0)}>{ format!("{}", k + 1) }</text>
                    </g> } }) }
                    <line class="wire" x1="35" y1="10" x2={format!("{:.1}", n as f64 * bw + 45.0)} y2="10" />
                    <line class="wire" x1="35" y1={format!("{:.1}", 10.0 + h)} x2={format!("{:.1}", n as f64 * bw + 45.0)} y2={format!("{:.1}", 10.0 + h)} />
                </svg>
                <figcaption>{ format!("Hits of the rotation fitted in the top k principal directions of each side, k under each bar; the upper line is the count, {}, the most there could be.", t.count) }{ mark(true) }</figcaption>
            </figure>
            <figure>
                <table class="numbers">
                    <tr><th>{ "k" }</th>{ for (1..=n).map(|k| html! { <th>{ k }</th> }) }</tr>
                    <tr><td>{ "hits" }</td>{ for t.sweep.iter().map(|v| html! { <td>{ hits(*v) }</td> }) }</tr>
                </table>
                { p(&format!("With all {} directions of the donor and the recipient's top {}, {}; Plato's Key, in all of the recipient's {}, gave {}.", n, n, hits(t.sweep[n - 1]), s.preset.width_b, hits(t.total(0)))) }
            </figure>
        </div>
    }
}

/// A list of numbers as the page writes them.
fn list(v: &[f64]) -> String {
    v.iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ")
}

/// One fact carried over in full, every number printed by the program.
fn worked(s: &SeedRun) -> Html {
    let w = &s.worked;
    let came = if w.picked == w.truth { "the true answer, so the fact comes back" } else { "not the true answer, so the fact does not come back" };
    html! {
        <section class="space" id="worked">
            <h2>{ format!("Worked in full: seed {}, fact {} carried over", s.seed, w.fact) }{ mark(true) }</h2>
            { p(&format!("Six facts held out; fact {} is the first of them that counts (the recipient answered it right, {}, before the damage, and its damaged key picks answer {}).", w.fact, w.truth, w.damaged)) }
            <ol class="prose">
                <li>{ format!("The donor's key for fact {}, its {} numbers: z = ({}).", w.fact, w.z.len(), list(&w.z)) }</li>
                <li>{ format!("The donor's mean over the 18 fitted facts: mu_A = ({}).", list(&w.mu_a)) }</li>
                <li>{ format!("Centered, z - mu_A = ({}).", list(&w.centered)) }</li>
                <li>{ format!("The scale s = |Y| / |X| = {}; the rotation R (12 by 10, from the SVD of the fitted keys) turns the centered key into the recipient's 12 coordinates, and s R (z - mu_A) = ({}).", show(w.scale), list(&w.turned)) }</li>
                <li>{ format!("The recipient's mean over the same 18 facts: mu_B = ({}).", list(&w.mu_b)) }</li>
                <li>{ format!("The mapped key, mu_B + s R (z - mu_A) = ({}).", list(&w.mapped)) }</li>
                <li>{ format!("Put in place of the damaged key, the recipient's unchanged second layer gives one score per answer: ({}).", list(&w.logits)) }</li>
                <li>{ format!("The largest score is answer {}'s: {}.", w.picked, came) }</li>
            </ol>
            { p("Every number here is printed by the program (its worked lines); the rotation's 120 numbers are left out, its product shown.") }
        </section>
    }
}

/// The keys compared with no map: mutual neighbors and principal angles.
fn geometry(s: &SeedRun) -> Html {
    let m = s.cosines.len();
    let (w, h) = (420.0, 200.0);
    let at = |i: usize, c: f64| (40.0 + (w - 60.0) * i as f64 / (m - 1) as f64, 10.0 + (h - 40.0) * (1.0 - c));
    let line = |v: &[f64]| v.iter().enumerate().map(|(i, c)| { let (x, y) = at(i, *c); format!("{x:.1},{y:.1}") }).collect::<Vec<_>>().join(" ");
    let chance = |k: usize| k as f64 / (s.preset.facts - 1) as f64;
    html! {
        <section class="space" id="geometry">
            <h2>{ format!("Seed {}: the two networks' keys compared, with no map", s.seed) }</h2>
            <div class="figure">
                <figure>
                    <table class="numbers">
                        <tr><th>{ "k" }</th><th>{ "the two networks" }</th><th>{ "shuffled (control)" }</th><th>{ "chance, k / 23" }</th></tr>
                        { for (0..s.knn.len()).map(|k| html! { <tr><td>{ k + 1 }</td><td>{ show(s.knn[k]) }</td><td>{ show(s.knn_shuffled[k]) }</td><td>{ show(chance(k + 1)) }</td></tr> }) }
                    </table>
                    { p(&format!("Mutual k-nearest neighbors over the 24 facts, before any damage. With k = 1, the share of facts whose nearest fact is the same in both networks is {}; for the shuffled control, {}. Each answer belongs to two facts, and a network that tells the answers apart is likely to put a fact's partner nearest it, so agreement at k = 1 is what the answers alone would give; k of 2 and more say more.", show(s.knn[0]), show(s.knn_shuffled[0]))) }
                </figure>
                <figure class="flat">
                    <svg viewBox={format!("0 0 {w} {h}")} role="img" aria-label={format!("seed {}: the cosines of the principal angles between the two networks' spans, beside random keys' and the shuffled control's", s.seed)}>
                        { for [0.0, 0.5, 1.0].iter().map(|c| { let (_, y) = at(0, *c); html! { <g>
                            <line class="wire" x1="40" y1={format!("{y:.1}")} x2={format!("{:.1}", w - 20.0)} y2={format!("{y:.1}")} />
                            <text class="lbl" x="5" y={format!("{:.1}", y + 4.0)}>{ format!("{c:.1}") }</text>
                        </g> } }) }
                        <polyline points={line(&s.cosines)} fill="none" stroke={LANDED} stroke-width="2" />
                        <polyline points={line(&s.cosines_random)} fill="none" stroke={RANDOM} stroke-width="2" />
                        <polyline points={line(&s.cosines_shuffled)} fill="none" stroke={RECIPIENT} stroke-width="2" stroke-dasharray="4 3" />
                    </svg>
                    <figcaption>{ format!("The {m} cosines of the principal angles, largest first, left to right. Orange: the two networks' spans; gray: random keys of the same widths; blue dashed: the recipient's facts shuffled (means of 5 draws). Grassmann distances: {}, {} and {}. From each network's span to the span of the answers alone (the 24 facts' answers as one-hot lists, centered: 11 dimensions), {} for the donor and {} for the recipient.", show(s.distance), show(s.distance_random), show(s.distance_shuffled), show(s.to_answers[0]), show(s.to_answers[1])) }{ mark(true) }</figcaption>
                </figure>
            </div>
        </section>
    }
}

fn analysis(runs: &[SeedRun]) -> Html {
    let n = runs.len();
    let mut out = vec![];
    for split in 0..2 {
        let (pool, count) = pooled(runs, split);
        let mut measures: Vec<String> = vec!["hits / count, pooled".to_string()];
        measures.extend(runs.iter().map(|s| format!("seed {} (count {})", s.seed, s.trials[split].count)));
        let names: Vec<&str> = measures.iter().map(|s| s.as_str()).collect();
        let rows: Vec<(&str, Vec<Cell>)> = ROWS.iter().enumerate().map(|(r, name)| {
            let mut cells = vec![Cell::measured(share(pool[r], count))];
            cells.extend(runs.iter().map(|s| Cell::measured(hits(s.trials[split].total(r)))));
            (*name, cells)
        }).collect();
        let ctl = pool[6].max(pool[7]).max(pool[8]);
        let sentences = vec![
            format!("{}, over {} seed{}: {} facts count. Plato's Key gives back {}, the least-squares scale {}, ridge {}, ridge rescaled {}, no alignment {}.", SPLITS[split], n, if n == 1 { "" } else { "s" }, count, hits(pool[0]), hits(pool[1]), hits(pool[2]), hits(pool[3]), hits(pool[4])),
            format!("The controls give back on average, over their 5 draws, {}, {} and {} facts (random rotations, shuffled pairs, random keys); the largest, {}, against Plato's Key's {}.", hits(pool[6]), hits(pool[7]), hits(pool[8]), hits(ctl), hits(pool[0])),
            {
                let per: Vec<String> = runs.iter().map(|s| format!("{} of {}", hits(s.trials[split].total(0)), s.trials[split].count)).collect();
                format!("Plato's Key seed by seed: {}.{}", per.join(", "), if pool[0] < ctl { " Here every map but the reference gives back fewer than the controls' average." } else { "" })
            },
        ];
        out.push(html! { <>
            <h3>{ SPLITS[split] }</h3>
            { comparison(&names, &rows, &sentences) }
        </> });
    }
    let geo_rows: Vec<(&str, Vec<Cell>)> = vec![
        ("mutual nearest neighbors, k = 1: the networks", runs.iter().map(|s| Cell::measured(show(s.knn[0]))).collect()),
        ("the same, shuffled (control)", runs.iter().map(|s| Cell::measured(show(s.knn_shuffled[0]))).collect()),
        ("Grassmann distance: the networks", runs.iter().map(|s| Cell::measured(show(s.distance))).collect()),
        ("the same, random keys (control)", runs.iter().map(|s| Cell::measured(show(s.distance_random))).collect()),
        ("the same, shuffled (control)", runs.iter().map(|s| Cell::measured(show(s.distance_shuffled))).collect()),
        ("Grassmann distance to the answers' span: the donor", runs.iter().map(|s| Cell::measured(show(s.to_answers[0]))).collect()),
        ("the same: the recipient", runs.iter().map(|s| Cell::measured(show(s.to_answers[1]))).collect()),
    ];
    let seeds: Vec<String> = runs.iter().map(|s| format!("seed {}", s.seed)).collect();
    let seed_names: Vec<&str> = seeds.iter().map(|s| s.as_str()).collect();
    let largest = runs.iter().map(|s| s.distance).fold(0.0, f64::max);
    let smallest_random = runs.iter().map(|s| s.distance_random.min(s.distance_shuffled)).fold(f64::INFINITY, f64::min);
    let near = runs.iter().map(|s| s.to_answers[0].max(s.to_answers[1])).fold(0.0, f64::max);
    let geo_sentences = vec![
        format!("The networks' Grassmann distance is at most {} over these seeds; the controls' at least {}.", show(largest), show(smallest_random)),
        format!("Each network's span lies at most {} from the span of the answers alone, which any network that separates the answers is pushed toward: how near the two spans are is about what the answers give, not more.", show(near)),
    ];
    html! { <>
        { for out }
        <h3>{ "The keys as geometry, before any damage" }</h3>
        { comparison(&seed_names, &geo_rows, &geo_sentences) }
        { for text::ANALYSIS.iter().map(|s| p(s)) }
    </> }
}

fn library_asides() -> Html {
    let shell = |lib: &str, alias: &str, name: &str, purpose: &str, reading: &str| match definition(lib, name) {
        Some(d) => lesson::explain::function(alias, &d, p(purpose), html! { <p>{ reading.to_string() }</p> }),
        None => html! {},
    };
    let own = |lib: &str, alias: &str, name: &str, purpose: &str, reading: &str| match definition(lib, name) {
        Some(d) => own_function(alias, &d, p(purpose), html! { <p>{ reading.to_string() }</p> }),
        None => html! {},
    };
    html! { <>
        { shell("Matrix", "mx:", "s_vd", "Every rotation (the SVD of Y X'), the principal directions of the sweep and of the view, and the bases of the two spans.", "One-sided Jacobi; largest singular value first.") }
        { shell("Matrix", "mx:", "o_rthonormal", "The random rotations' orthonormal columns, and the bases of random keys' spans.", "Modified Gram-Schmidt, twice; a dependent row is dropped.") }
        { shell("Trig", "tr:", "a_cos", "The principal angles from their cosines.", "From the arcsine, by the half-angle.") }
        { own("Kit", "kt:", "n_ormals", "The controls' random numbers, seeded.", "Kit's seeded normal draw, shaped to rows by columns.") }
        { own("Kit", "kt:", "u_niform", "The seeded orders: the facts held out, the answers held out, the shuffles.", "Kit's seeded uniform draw; its grade is a seeded order.") }
    </> }
}

#[function_component(Part2)]
pub fn part2() -> Html {
    // Seed 1 runs after the first paint, then each next seed after the
    // one before, so the reader has the frames and each finished seed
    // while the others run.
    let runs = use_state(Vec::<Result<SeedRun, String>>::new);
    {
        let runs = runs.clone();
        let n = runs.len();
        let go = n < SEEDS && runs.last().is_none_or(|r| r.is_ok());
        use_effect_with(n, move |_| {
            let timer = go.then(|| {
                let runs = runs.clone();
                Timeout::new(60, move || {
                    let mut v = (*runs).clone();
                    v.push(run(n + 1));
                    runs.set(v);
                })
            });
            move || drop(timer)
        });
    }
    let choice = use_state(|| (0usize, 0usize, None::<(usize, usize)>));
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let a = angle.clone(); Callback::from(move |n: Angle| a.set(n)) };
    let done: Vec<SeedRun> = runs.iter().filter_map(|r| r.as_ref().ok().cloned()).collect();
    let failed = runs.iter().find_map(|r| r.as_ref().err().cloned());
    let (seed, split, before) = *choice;
    let seed = seed.min(done.len().saturating_sub(1));
    let pick_seed = { let c = choice.clone(); Callback::from(move |k: usize| c.set((k, c.1, Some((c.0, c.1))))) };
    let pick_split = { let c = choice.clone(); Callback::from(move |k: usize| c.set((c.0, k, Some((c.0, c.1))))) };
    let status = match (&failed, done.len()) {
        (Some(e), _) => format!("X_eTaL stopped: {e}"),
        (None, n) if n < SEEDS => format!("Seeds run so far: {n} of {SEEDS}; seed {} is running in your browser (a few seconds each).", n + 1),
        _ => format!("All {SEEDS} seeds run."),
    };
    let src = program(1);
    let linker = Linker::of(&src);
    let body = match done.get(seed) {
        None => html! {},
        Some(s) => {
            let t = &s.trials[split];
            let change = match before {
                Some((bs, bt)) if (bs, bt) != (seed, split) && bs < done.len() => format!(
                    "From seed {}, {} to seed {}, {}: {}; the count went from {} to {}.",
                    done[bs].seed, SPLITS[bt], s.seed, SPLITS[split],
                    lesson::narrate::moved("Plato's Key's hits", done[bs].trials[bt].total(0), t.total(0)),
                    done[bs].trials[bt].count, t.count
                ),
                _ => "Choose a seed and a split; the sentence here then says how the hits moved.".to_string(),
            };
            let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
            let seed_names: Vec<String> = done.iter().map(|s| format!("seed {}", s.seed)).collect();
            let split_names: Vec<String> = SPLITS.iter().map(|s| s.to_string()).collect();
            html! { <>
                <section class="space" id="choose">
                    <h2>{ "Choose a seed and a split" }</h2>
                    { buttons("the seed", &seed_names, seed, pick_seed) }
                    { buttons("the split", &split_names, split, pick_split) }
                    <p class="prose" role="status">{ change }</p>
                </section>
                { training(s) }
                <section class="space" id="grid">
                    <h2>{ "Which facts came back, map by map" }</h2>
                    <div class="figure">
                        { grid(s, split) }
                        <figure>
                            <table class="numbers">
                                <tr><td>{ "the held-out facts" }</td><td>{ t.probe.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(", ") }</td></tr>
                                <tr><td>{ "facts that count" }</td><td>{ t.count }</td></tr>
                                <tr><td>{ "the readout unchanged by the damage" }</td><td>{ if t.kept { "yes" } else { "no" } }</td></tr>
                                <tr><td>{ "Plato's Key's scale" }</td><td>{ show(t.scale) }</td></tr>
                                <tr><td>{ "its rotation's |R'R - I|" }</td><td>{ show(t.orth) }</td></tr>
                                <tr><td>{ "its residual on the 18 fitted pairs" }</td><td>{ show(t.resid_fit) }</td></tr>
                                <tr><td>{ "on the 6 held out" }</td><td>{ show(t.resid_held) }</td></tr>
                            </table>
                            { p("The residual is the distance from the mapped donor keys to the recipient's own (undamaged) keys, over the recipient's spread about its mean: 0 is exact, 1 is as far as the mean. A fact can come back with a large residual: the readout only needs the key nearer the right answer than any other.") }
                        </figure>
                    </div>
                </section>
                { worked(s) }
                <section class="space" id="view">
                    <h2>{ "Both networks' keys in one view" }</h2>
                    { p("The recipient's 24 keys (blue, the 6 held out in the first split numbered; gray, the others) and the donor's keys carried over by Plato's Key fitted on the first split's 18 facts (orange), in the recipient's top three principal directions about its mean; a red line joins each fact's two. The keys are undamaged here, so every fact has its true place.") }
                    <div class="figure">
                        <figure class="turning">
                            <Turning scene={view_scene(s)} angle={*angle} {turned} size={440.0}
                                label={format!("seed {}: the recipient's keys and the donor's carried over, turned {yaw} degrees round and {pitch} degrees toward you", s.seed)} />
                            <figcaption>{ format!("Seed {}. Turned {yaw} degrees round and {pitch} degrees toward you; the picture turns about its vertical axis, and turning changes no number.", s.seed) }{ mark(true) }</figcaption>
                        </figure>
                        <figure class="flat">
                            { view_flat(s) }
                            <figcaption>{ "The same, flat: the first two principal directions across and up." }{ mark(true) }</figcaption>
                        </figure>
                    </div>
                </section>
                <section class="space" id="sweep">
                    <h2>{ format!("Fewer directions: the rotation in the top k components ({})", SPLITS[split]) }</h2>
                    { sweep(s, split) }
                </section>
                { geometry(s) }
            </> }
        }
    };
    let after = if done.is_empty() { html! { <p class="notice" role="status">{ "The comparison follows when the first seed has run." }</p> } } else { analysis(&done) };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("platos-key".into())}>
        <header>{ header("Plato's Key, part 2: carrying a memory across", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|s| p(s)) }
                <p class="links"><a href="./">{ "Part 1: the map on constructed keys" }</a>{ " · " }<a href={POST}>{ "The Plato's Key post (Hazy Research, 2026-11-25)" }</a>{ " · " }<a href={DOCUMENT}>{ "The literate document this demo is built from (docs/platos-key.org)" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Rationale, "The idea: damage one network, lend it the other's keys", html! { <>{ for text::RATIONALE.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|s| p(s)) }</> }) }
            { frame(INTUITION, "The intuition: two mental maps of one list", html! { <>{ for text::INTUITION.iter().map(|s| p(s)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: recovery, maps, controls, neighbors, angles", html! { <>{ for text::MATHEMATICS.iter().map(|s| p(s)) }</> }) }
            { frame(EXPERIMENT, "The experiment: five seeds, two splits", html! { <>{ for text::EXPERIMENT.iter().map(|s| p(s)) }</> }) }
            { frame(RUN, "The run: trained offline, measured here", html! { <>
                { for text::RUN.iter().map(|s| p(s)) }
                <p class="notice" role="status">{ status }</p>
            </> }) }
            { body }
            { frame(ANALYSIS, "The analysis: the record over the seeds", after) }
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
                <p class="links"><a href={DOCUMENT}>{ "The literate document, docs/platos-key.org, on GitHub" }</a></p>
                <h3>{ "The library functions behind the measures" }</h3>
                { library_asides() }
                <h3>{ "Every library function the program calls" }</h3>
                { functions(&src) }
                <h3>{ "The program" }</h3>
                { linker.block(&src) }
                <h3>{ "The offline runs" }</h3>
                <pre>{ crate::transfer::RUNS }</pre>
                <p class="links"><a href="../doc/demos-platos-key-platos-transfer.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
