//! The views of part 2: the three trainings compared, the learned field
//! on the sphere turning and on a flat map with the points carried
//! along it step by step, how far each way leaves the sphere by step,
//! and the circle. Presentation only: every number is one the program
//! printed, and every state drawn is one it recorded.

use yew::prelude::*;

use lesson::eli5::p;
use lesson::narrate;
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, mark, Cell};

use crate::flows::{Flows, P3, KINDS};

const CLASS: [&str; 3] = ["#e8590c", "#1c7ed6", "#2b8a3e"];
const WAY: [&str; 3] = ["#868e96", "#e8590c", "#2b8a3e"];
const WAY_DASH: [Option<&str>; 3] = [None, Some("5 3"), None];
pub const CIRCLE_RUNS: [&str; 3] = ["learned, held to the circle", "learned, held to the sphere", "written down, held to the sphere"];

fn show(x: f64) -> String {
    format!("{x:.4}")
}

fn tiny(x: f64) -> String {
    if x == 0.0 {
        "0".into()
    } else if x.abs() < 0.001 || x.abs() >= 100000.0 {
        format!("{x:.2e}")
    } else {
        format!("{x:.4}")
    }
}

/// The shared view turns about y; the program writes the sphere with z
/// up, so points are turned a quarter turn about x for drawing, (x, y,
/// z) to (x, z, -y): a rotation, nothing changes meaning.
fn upright(q: P3) -> [f64; 3] {
    [q[0], q[2], -q[1]]
}

fn buttons(names: &[String], chosen: usize, label: &str, pick: Callback<usize>) -> Html {
    html! {
        <div class="controls" role="group" aria-label={label.to_string()}>
            { for names.iter().enumerate().map(|(k, n)| {
                let pick = pick.clone();
                html! { <button class={classes!((chosen == k).then_some("on"))} onclick={Callback::from(move |_| pick.emit(k))} aria-pressed={if chosen == k { "true" } else { "false" }}>{ n.clone() }</button> }
            }) }
        </div>
    }
}

// -- the trainings compared

fn loss_chart(f: &Flows) -> Html {
    let (w, hh) = (420.0, 230.0);
    let n = f.preset.epochs;
    let (lo, hi) = (0.1_f64.log10(), 3.0_f64.log10());
    let at = |k: usize, v: f64| {
        let x = 34.0 + (w - 44.0) * k as f64 / n as f64;
        let l = v.max(0.1).min(3.0).log10();
        format!("{x:.1},{:.1}", hh - 24.0 - (hh - 36.0) * (l - lo) / (hi - lo))
    };
    html! {
        <svg viewBox={format!("0 0 {w} {hh}")} role="img" aria-label="the training loss by epoch of the three ways on a logarithmic scale from 0.1 to 3: flat gray, flat put back at the end orange dashed, held to the sphere green">
            <line class="axis" x1="34" y1={format!("{:.1}", hh - 24.0)} x2={format!("{:.1}", w - 10.0)} y2={format!("{:.1}", hh - 24.0)} />
            <line class="axis" x1="34" y1="12" x2="34" y2={format!("{:.1}", hh - 24.0)} />
            <text class="axis-lbl" x="38" y="12">{ "training loss, 3 at the top to 0.1 at the bottom (log scale)" }</text>
            <text class="axis-lbl" x="34" y={format!("{:.1}", hh - 8.0)}>{ "epoch 0" }</text>
            <text class="axis-lbl" x={format!("{:.1}", w - 64.0)} y={format!("{:.1}", hh - 8.0)}>{ format!("epoch {n}") }</text>
            { for f.ways.iter().enumerate().map(|(k, way)| {
                let pts: Vec<String> = way.loss.iter().enumerate().map(|(i, l)| at(i, *l)).collect();
                html! { <polyline points={pts.join(" ")} fill="none" stroke={WAY[k]} stroke-width="2" stroke-dasharray={WAY_DASH[k].map(|s| s.to_string())} /> }
            }) }
        </svg>
    }
}

fn off_chart(f: &Flows) -> Html {
    let (w, hh) = (420.0, 230.0);
    let n = f.preset.steps;
    let (lo, hi) = (-17.0_f64, 1.0_f64);
    let at = |k: usize, v: f64| {
        let x = 34.0 + (w - 44.0) * k as f64 / n as f64;
        let l = v.max(1e-17).log10().min(hi);
        format!("{x:.1},{:.1}", hh - 24.0 - (hh - 36.0) * (l - lo) / (hi - lo))
    };
    html! {
        <svg viewBox={format!("0 0 {w} {hh}")} role="img" aria-label="how far from the sphere the points are at each step of the flow, the largest over the points, on a logarithmic scale from 1e-17 to 10: flat gray and flat put back orange dashed rise to about 0.4 and 3; held to the sphere green stays at rounding">
            <line class="axis" x1="34" y1={format!("{:.1}", hh - 24.0)} x2={format!("{:.1}", w - 10.0)} y2={format!("{:.1}", hh - 24.0)} />
            <line class="axis" x1="34" y1="12" x2="34" y2={format!("{:.1}", hh - 24.0)} />
            <text class="axis-lbl" x="38" y="12">{ "largest | |x| - 1 | over the points, 10 at the top to 1e-17 at the bottom (log scale)" }</text>
            <text class="axis-lbl" x="34" y={format!("{:.1}", hh - 8.0)}>{ "step 0" }</text>
            <text class="axis-lbl" x={format!("{:.1}", w - 54.0)} y={format!("{:.1}", hh - 8.0)}>{ format!("step {n}") }</text>
            { for f.ways.iter().enumerate().map(|(k, way)| {
                let pts: Vec<String> = way.off_largest.iter().enumerate().map(|(i, v)| at(i, *v)).collect();
                html! { <polyline points={pts.join(" ")} fill="none" stroke={WAY[k]} stroke-width="2" stroke-dasharray={WAY_DASH[k].map(|s| s.to_string())} /> }
            }) }
        </svg>
    }
}

pub fn training(f: &Flows) -> Html {
    let pr = &f.preset;
    let rows: Vec<(&str, Vec<Cell>)> = KINDS.iter().zip(&f.ways).map(|(n, w)| (*n, vec![
        Cell::measured(show(w.train_loss)),
        Cell::measured(format!("{:.3}", w.train_accuracy)),
        Cell::measured(show(w.held_loss)),
        Cell::measured(format!("{:.3}", w.held_accuracy)),
        Cell::measured(tiny(w.off_largest.iter().copied().fold(0.0, f64::max))),
        Cell::analytical(format!("{} (counted from the formulas; tanh not counted, the same for all three)", w.cost as i64)),
    ])).collect();
    let (fl, rp, sp) = (&f.ways[0], &f.ways[1], &f.ways[2]);
    let sentences = vec![
        format!("Held-out accuracy at the end: {:.3} flat, {:.3} flat put back, {:.3} held to the sphere ({} held-out points, so one point is 1/{} of it) (measured).", fl.held_accuracy, rp.held_accuracy, sp.held_accuracy, f.held.len(), f.held.len()),
        format!("Held-out loss at the end: {} flat, {} put back, {} held (measured).", show(fl.held_loss), show(rp.held_loss), show(sp.held_loss)),
        format!("The largest distance from the sphere along the way: {} flat, {} put back (before its repair), {} held to the sphere (measured).", tiny(fl.off_largest.iter().copied().fold(0.0, f64::max)), tiny(rp.off_largest.iter().copied().fold(0.0, f64::max)), tiny(sp.off_largest.iter().copied().fold(0.0, f64::max))),
        narrate::count("Multiplies per point for one run of the flow, from flat to held to the sphere,", fl.cost as usize, sp.cost as usize, None) + ".",
    ];
    html! {
        <section class="space" id="learned">
            <h2>{ "Part 2: a field learned from data" }</h2>
            { p(&format!("The data: the kit's directional points, {} classes of {} points each round a seeded direction, put on the unit sphere; {} trained on and {} [held out|held-out]. The field: a small network, {} weights, v(x) = W2 tanh(W1 x + b1) + b2 with {} hidden values. Inference is following the field: a point is carried {} steps of {}, and its class is read from where it ends, the nearest of three targets (the x, y and z axes, one per class). Training lowers the mean squared distance from the end to the class's target, by plain gradient descent at rate {} for {} epochs, its gradient carried back through every step.", pr.classes, pr.per, f.train.len(), f.held.len(), 7 * pr.hidden + 3, pr.hidden, pr.steps, pr.step, pr.rate, pr.epochs)) }
            { p("Three ways of following the same field, from the same start, data, split, network, steps and step size: flat (x + s v(x), free to leave the sphere); flat and put back on the sphere at the end; and held to the sphere (only the field's part along the sphere at each point, each step a retraction back onto it, Manifold's s_phereFlow).") }
            <div class="figure">
                <figure class="flat">
                    { loss_chart(f) }
                    <figcaption>{ "The training loss by epoch, flat gray, put back orange dashed, held green (measured, from the offline records the page checks; the five trainings are the three ways and two on the circle)." }{ mark(true) }</figcaption>
                </figure>
                <figure class="flat">
                    { off_chart(f) }
                    <figcaption>{ "How far from the sphere the points are at each step of the trained flow, the largest over all 60 points (measured). The put-back way is measured before its one repair at the end." }{ mark(true) }</figcaption>
                </figure>
            </div>
            { comparison(&["training loss", "training accuracy", "held-out loss", "held-out accuracy", "largest distance from the sphere", "multiplies per point per run"], &rows, &sentences) }
            <p class="note">{ format!("The gradient through the unrolled steps was checked against central differences at every weight on a tiny case (four points, two steps): the largest gaps {}, {} and {} for the three ways. The trainings were run offline (train/train.sh, ten seconds on the command line, too long for a page); the page read their records and trained each run's first {} epochs again: the largest gap from the records is {}.", tiny(f.gradient_gaps[0]), tiny(f.gradient_gaps[1]), tiny(f.gradient_gaps[2]), pr.page_epochs, tiny(f.page_gap)) }{ mark(true) }</p>
        </section>
    }
}

// -- the learned field on the sphere

fn sphere_scene(f: &Flows, way: usize, step: usize) -> Scene {
    let w = &f.ways[way];
    let mut segments = Vec::new();
    for i in 0..f.y.len() {
        for k in 0..step {
            segments.push(Segment { from: upright(w.states[k][i]), to: upright(w.states[k + 1][i]), color: CLASS[f.y[i] - 1].into(), arrow: false });
        }
    }
    let mut points: Vec<Point> = (0..f.y.len()).map(|i| Point { at: upright(w.states[step][i]), color: CLASS[f.y[i] - 1].into(), label: String::new() }).collect();
    for (c, name) in ["class 1's target", "class 2's target", "class 3's target"].iter().enumerate() {
        let mut t = [0.0; 3];
        t[c] = 1.0;
        points.push(Point { at: upright(t), color: "#212529".into(), label: name.to_string() });
    }
    Scene { points, segments, wires: f.parallels.iter().chain(&f.meridians).map(|w| w.iter().map(|q| upright(*q)).collect()).collect() }
}

fn map(f: &Flows, way: usize, step: usize) -> Html {
    let (w, hh) = (480.0, 240.0);
    let at = |ll: [f64; 2]| (w / 2.0 + ll[0] / std::f64::consts::PI * (w / 2.0 - 10.0), hh / 2.0 - ll[1] / (std::f64::consts::PI / 2.0) * (hh / 2.0 - 10.0));
    let wy = &f.ways[way];
    let top = wy.map.iter().map(|a| (a[0] * a[0] + a[1] * a[1]).sqrt()).fold(0.0, f64::max);
    let k = if top > 0.0 { 0.35 / top } else { 0.0 };
    html! {
        <svg viewBox={format!("0 0 {w} {hh}")} role="img" aria-label="a flat map of the sphere, longitude across and latitude up, with the learned field's arrows along the sphere at a grid of points and the 60 points where they are at the chosen step, colored by class">
            <defs><marker id="mhead" viewBox="0 0 6 6" refX="5" refY="3" markerWidth="5" markerHeight="5" orient="auto"><path d="M0,0 L6,3 L0,6 z" fill="#adb5bd" /></marker></defs>
            <rect x="10" y="10" width={format!("{}", w - 20.0)} height={format!("{}", hh - 20.0)} fill="none" stroke="#495057" />
            <line class="axis" x1="10" y1={format!("{:.1}", hh / 2.0)} x2={format!("{:.1}", w - 10.0)} y2={format!("{:.1}", hh / 2.0)} />
            { for f.map_points.iter().zip(&wy.map).map(|(q, a)| {
                let (x, y) = at(*q);
                let (x2, y2) = at([q[0] + k * a[0], q[1] + k * a[1]]);
                html! { <line x1={format!("{x:.1}")} y1={format!("{y:.1}")} x2={format!("{x2:.1}")} y2={format!("{y2:.1}")} stroke="#adb5bd" stroke-width="1" marker-end="url(#mhead)" /> }
            }) }
            { for wy.lon_lat[step].iter().enumerate().map(|(i, q)| {
                let (x, y) = at(*q);
                let ring = f.held.contains(&(i + 1));
                html! { <circle cx={format!("{x:.1}")} cy={format!("{y:.1}")} r={if ring { "3.5" } else { "2.5" }} fill={if ring { "none" } else { CLASS[f.y[i] - 1] }} stroke={CLASS[f.y[i] - 1]} stroke-width="1.2" /> }
            }) }
            <text class="axis-lbl" x="14" y="22">{ "longitude -180 to 180 degrees across, latitude -90 to 90 up; the equator as a line" }</text>
        </svg>
    }
}

pub fn sphere_section(f: &Flows, way: usize, step: usize, before: (usize, usize), angle: Angle, turned: Callback<Angle>, pick_way: Callback<usize>, pick_step: Callback<usize>) -> Html {
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let way_names: Vec<String> = KINDS.iter().map(|s| s.to_string()).collect();
    let step_names: Vec<String> = (0..=f.preset.steps).map(|k| format!("after {k} steps")).collect();
    let wy = &f.ways[way];
    let sentence = if before == (way, step) {
        "Pick a way or a step to read what changes.".to_string()
    } else if before.0 != way {
        format!("The largest distance from the sphere at step {step}: {} for {}, {} for {} (measured).", tiny(f.ways[before.0].off_largest[step]), KINDS[before.0], tiny(wy.off_largest[step]), KINDS[way])
    } else {
        format!("The largest distance from the sphere for {}: {} at step {}, {} at step {step} (measured).", KINDS[way], tiny(wy.off_largest[before.1]), before.1, tiny(wy.off_largest[step]))
    };
    html! {
        <section class="space" id="carried">
            <h2>{ "The learned field, and the points carried along it" }</h2>
            { p("Pick a way and a number of steps. Both buttons change both pictures. The sphere shows every point where the field trained that way has carried it after that many steps, with its path so far, colored by class; the black points are the three targets. The map beside it shows that field's tangent parts and the same points at the same step, flat. Nothing is recomputed: the states are the ones the program recorded.") }
            { buttons(&way_names, way, "the way of following the field", pick_way) }
            { buttons(&step_names, step, "the step of the flow to show", pick_step) }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={sphere_scene(f, way, step)} angle={angle} {turned} size={420.0}
                        label={format!("the unit sphere with the 60 points carried {step} steps by the learned field ({}), their paths so far colored by class, and the three targets in black; turned {yaw} degrees round and {pitch} degrees toward you", KINDS[way])} />
                    <figcaption>{ format!("The sphere in three dimensions, turned {yaw} degrees round and {pitch} degrees toward you; drag, use the arrow keys once it has the focus, or swipe to turn it (turning changes no number). The field is learned; the points and paths are the states the program recorded (measured), the wire lines show where the sphere is (analytical). A flat way's point off the sphere is drawn where it is, inside or outside the wires. The program writes z up; the picture turns every point a quarter turn about x to draw it, a rotation that changes nothing.") }{ mark(true) }{ mark(false) }</figcaption>
                </figure>
                <figure class="flat">
                    { map(f, way, step) }
                    <figcaption>{ format!("The flat map: the tangent part of the field trained {} at a grid of 12 longitudes by 5 latitudes from -60 to 60 degrees, its east and north parts, all arrows scaled by one factor and drawn without correcting for the map's stretch (learned, measured); the points at step {step} at their longitude and latitude (for a point off the sphere, its direction's), held-out points ringed. A map stretches the sphere near the poles.", KINDS[way]) }{ mark(true) }</figcaption>
                </figure>
            </div>
            <div class="figure">
                <figure>
                    <p class="narrated">{ sentence }</p>
                    <table class="numbers">
                        <thead><tr><th>{ "step" }</th>{ for KINDS.iter().map(|k| html! { <th>{ format!("{k}: largest; mean distance from the sphere") }</th> }) }</tr></thead>
                        <tbody>{ for (0..=f.preset.steps).map(|k| html! {
                            <tr class={classes!((k == step).then_some("sum"))}><td>{ k }</td>{ for f.ways.iter().map(|w| html! { <td>{ format!("{}; {}", tiny(w.off_largest[k]), tiny(w.off_mean[k])) }</td> }) }</tr>
                        }) }</tbody>
                    </table>
                    <p class="note">{ format!("At step 0 every point is on the sphere but for rounding. Held to the sphere, every step lands on it, to under the tolerance {} the program checks. The outward part of the flat way's learned arrow, at the map's grid, is up to {}: that is what takes a flat step off the sphere. The put-back way strays farther ({}, measured); why is a reading, not tested: its loss sees only the end after it is put back, so nothing in its training holds the length.", f.preset.tol, tiny(f.ways[0].normal.iter().map(|x| x.abs()).fold(0.0, f64::max)), tiny(f.ways[1].off_largest.iter().copied().fold(0.0, f64::max))) }{ mark(true) }</p>
                </figure>
            </div>
        </section>
    }
}

// -- the circle

fn circle_scene(f: &Flows, run: usize, step: usize) -> Scene {
    let states = [&f.circle, &f.lift, &f.written][run];
    let colors = ["#e8590c", "#1c7ed6"];
    let mut segments = Vec::new();
    for i in 0..f.circle_classes.len() {
        for k in 0..step {
            segments.push(Segment { from: upright(states[k][i]), to: upright(states[k + 1][i]), color: colors[f.circle_classes[i] - 1].into(), arrow: false });
        }
    }
    let mut points: Vec<Point> = (0..f.circle_classes.len()).map(|i| Point { at: upright(states[step][i]), color: colors[f.circle_classes[i] - 1].into(), label: String::new() }).collect();
    points.push(Point { at: upright([1.0, 0.0, 0.0]), color: "#212529".into(), label: "class 1's target".into() });
    points.push(Point { at: upright([-1.0, 0.0, 0.0]), color: "#212529".into(), label: "class 2's target".into() });
    Scene { points, segments, wires: f.parallels.iter().chain(&f.meridians).map(|w| w.iter().map(|q| upright(*q)).collect()).collect() }
}

pub fn circle_section(f: &Flows, run: usize, step: usize, angle: Angle, turned: Callback<Angle>, pick_run: Callback<usize>, pick_step: Callback<usize>) -> Html {
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let run_names: Vec<String> = CIRCLE_RUNS.iter().map(|s| s.to_string()).collect();
    let n = f.preset.circle_steps;
    let marks: Vec<usize> = (0..=4).map(|i| i * n / 4).collect();
    let step_names: Vec<String> = marks.iter().map(|k| format!("after {k} steps")).collect();
    let chosen = marks.iter().position(|k| *k == step).unwrap_or(0);
    let marks2 = marks.clone();
    let pick = Callback::from(move |i: usize| pick_step.emit(marks2[i]));
    let r = f.circle_row;
    html! {
        <section class="space" id="circle">
            <h2>{ "What a flow cannot do: two classes interleaved round a circle" }</h2>
            { p(&format!("{} points round the circle z = 0 (the sphere's equator), the classes alternating, 1 2 1 2 ...; class 1's target is (1, 0, 0), class 2's (-1, 0, 0). A flow held to the circle cannot carry a point past its neighbor: the paths of a flow cannot cross, so the order round the circle is kept, the classes keep alternating, and they cannot all reach their targets. On the sphere, one more direction is free, and a point can go round its neighbor. The same network and start were trained both ways, {} steps of {}, {} epochs at rate {}; and beside them a field written down, not learned, that lifts one class north and the other south.", f.preset.circle_points, n, f.preset.circle_step, f.preset.circle_epochs, f.preset.circle_rate)) }
            { buttons(&run_names, run, "the circle's run to show", pick_run) }
            { buttons(&step_names, chosen, "the step of the circle's run to show", pick) }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={circle_scene(f, run, step)} angle={angle} {turned} size={380.0}
                        label={format!("the sphere with the circle's {} points carried {step} steps ({}), class 1 orange and class 2 blue, and the two targets in black; turned {yaw} degrees round and {pitch} degrees toward you", f.preset.circle_points, CIRCLE_RUNS[run])} />
                    <figcaption>{ format!("{}, step {step} of {n}: the recorded states (measured{}). Turning changes no number.", CIRCLE_RUNS[run], if run == 2 { "; the field itself is an illustration, written down, not learned" } else { "" }) }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <table class="numbers">
                        <thead><tr><th>{ "run" }</th><th>{ "loss at the end" }</th><th>{ "accuracy at the end" }</th><th>{ "order round the circle kept at every step" }</th><th>{ "largest |z| along the way" }</th></tr></thead>
                        <tbody>
                            <tr><td>{ CIRCLE_RUNS[0] }</td><td>{ show(r[0]) }</td><td>{ format!("{:.3}", r[1]) }</td><td>{ if r[2] == 1.0 { "yes" } else { "no" } }</td><td>{ "0 (on the circle)" }</td></tr>
                            <tr><td>{ CIRCLE_RUNS[1] }</td><td>{ show(r[3]) }</td><td>{ format!("{:.3}", r[4]) }</td><td>{ "(not held to it)" }</td><td>{ show(r[5]) }</td></tr>
                            <tr><td>{ CIRCLE_RUNS[2] }</td><td>{ "no loss: it is not trained and carries no point to a target" }</td><td>{ format!("not read from x; the sign of z separates the classes for {:.3} of the points", f.written_separates) }</td><td>{ "(not held to it)" }</td><td>{ "it lifts every point off the circle" }</td></tr>
                        </tbody>
                    </table>
                    <p class="note">{ format!("Held to the circle the learned flow kept the order round the circle at all {} recorded states (steps of a finite size could have broken it; the program checks), so the classes still alternate, and at most 5 of 8 could be read correctly; its accuracy is {:.3}. Both learned runs moved little: their loss went from {} and {} before training to the values in the table. Held to the sphere the learned flow left the circle (|z| up to {}) but training did not find a separation either (accuracy {:.3}): the extra direction makes one possible, not found. The written field (the part along the sphere of (0, 0, (x^2 - y^2)^2 - 4 x^2 y^2), which on the circle is cos 4 theta) carries class 1 north and class 2 south, separating them by the sign of z ({:.3}); held to the circle the same field has nothing left to follow (its largest arrow there {}). A flow moves points without tearing the circle or passing one point through another, which is why the order is kept; changing that (the space's topology) is for a later page, not shown here.", f.order_kept.len(), r[1], show(f.circle_loss[0]), show(f.lift_loss[0]), show(r[5]), r[4], f.written_separates, tiny(f.circle_field)) }{ mark(true) }{ mark(false) }</p>
                </figure>
            </div>
        </section>
    }
}

pub fn analysis(f: &Flows) -> Html {
    let (fl, rp, sp) = (&f.ways[0], &f.ways[1], &f.ways[2]);
    html! { <>
        <h3>{ "Part 2: what holding the flow to the sphere bought and cost" }</h3>
        { p(&format!("Read against the plan written before the first training: holding the flow to the sphere should keep every point on it (it did: the largest distance {} against {} flat) at a cost in multiplies ({} per point per run against {}); nothing was predicted about accuracy. It did not change held-out accuracy here: {:.3}, {:.3} and {:.3} for flat, put back and held, all three the same count of {} held-out points; the held-out loss was {} held against {} flat and {} put back. A null result for accuracy at this size, recorded as one; what the constraint bought is that the flow's states mean something on the sphere at every step, not only at the end.", tiny(sp.off_largest.iter().copied().fold(0.0, f64::max)), tiny(fl.off_largest.iter().copied().fold(0.0, f64::max)), sp.cost as i64, fl.cost as i64, fl.held_accuracy, rp.held_accuracy, sp.held_accuracy, f.held.len(), show(sp.held_loss), show(fl.held_loss), show(rp.held_loss))) }
        { p("Decided after trial runs, not before: at a rate of 0.5 the flat training diverged (its loss passed 1e17), so the rate was lowered to 0.2 for all three ways before the recorded runs; on the circle, four evenly spaced points stalled training, so the recorded runs use eight points, each turned by its own seeded amount of at most 0.15 radians (about 9 degrees); and the written field was added after the learned run on the sphere did not separate the classes.") }
        { p("The limits: one data set of 60 points in three dimensions, one network of 45 weights, one seed, one rate for all three ways (not tuned for each), six steps. The flat way's points left the sphere by up to a few tenths, and its held-out accuracy was the same, 13 of 15 (the classes here are told apart by direction, which a point off the sphere still has: a reading, not tested). Training accuracy differs by one point of 45 (0.911 against 0.933), and the held-out loss gap (0.203 against 0.239) is one seed and 15 points. On the circle, the flow's limit is a theorem about flows (the paths of a flow cannot cross); the run shows it held for these steps, and that the learned run with the extra direction did not find the separation the written field shows exists.") }
    </> }
}
