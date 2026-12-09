//! The page, on the shared teaching shell and turning view: the arc of
//! frames; the worked centering; the plane's two recipients with the
//! closed form and the SVD fit; the five constructed recipients turning,
//! with where each map sends the held-out keys; the record of every case
//! as the comparison table; the rank sweep; the chain. Presentation
//! only: every number and point is one X_eTaL printed.

use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use lesson::explain::definition;
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, functions, mark, own_function, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::micro::{program, run, Alignment, P2, CASES, FLAT_FITS, MAPS};
use crate::text;

/// The literate document this demo is built from, on GitHub (which renders Org).
pub const DOCUMENT: &str = "https://github.com/softwarewrighter/X_eTaL-manifolds/blob/main/docs/platos-key.org";
/// The post the demo follows.
pub const POST: &str = "https://hazyresearch.stanford.edu/blog/2026-11-25-platos-key";

fn show(x: f64) -> String {
    if x != 0.0 && x.abs() < 0.00005 {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

const FITTED: &str = "#868e96";
const TRUE: &str = "#1c7ed6";
const LANDED: &str = "#e8590c";
const OTHER: &str = "#2b8a3e";
const MISS: &str = "#c92a2a";

const W: f64 = 360.0;

/// A box fitting every point given, with a margin, the same scale on both axes.
fn fit(points: &[P2]) -> impl Fn(P2) -> (f64, f64) {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for q in points {
        for i in 0..2 {
            lo[i] = lo[i].min(q[i]);
            hi[i] = hi[i].max(q[i]);
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]) + 1.0;
    let mid = [(hi[0] + lo[0]) / 2.0, (hi[1] + lo[1]) / 2.0];
    move |q: P2| (W / 2.0 + (W - 40.0) * (q[0] - mid[0]) / span, W / 2.0 - (W - 40.0) * (q[1] - mid[1]) / span)
}

fn dot(at: (f64, f64), r: f64, fill: &str, stroke: &str) -> Html {
    html! { <circle cx={format!("{:.1}", at.0)} cy={format!("{:.1}", at.1)} r={format!("{r}")} fill={fill.to_string()} stroke={stroke.to_string()} stroke-width="2" /> }
}

fn cross(at: (f64, f64), color: &str) -> Html {
    let (x, y) = at;
    html! { <g stroke={color.to_string()} stroke-width="2.5">
        <line x1={format!("{:.1}", x - 6.0)} y1={format!("{:.1}", y - 6.0)} x2={format!("{:.1}", x + 6.0)} y2={format!("{:.1}", y + 6.0)} />
        <line x1={format!("{:.1}", x - 6.0)} y1={format!("{:.1}", y + 6.0)} x2={format!("{:.1}", x + 6.0)} y2={format!("{:.1}", y - 6.0)} />
    </g> }
}

/// One recipient in the plane: its four fitted points, its two probes
/// where they belong, and where the closed form and the SVD fit send
/// the donor's probes.
fn plane(label: &str, fitted: &[P2], truth: &[P2], closed: &[P2], svd: &[P2]) -> Html {
    let all: Vec<P2> = fitted.iter().chain(truth).chain(closed).chain(svd).copied().collect();
    let at = fit(&all);
    html! {
        <svg viewBox={format!("0 0 {W} {W}")} role="img" aria-label={label.to_string()}>
            { for fitted.iter().map(|q| dot(at(*q), 5.0, FITTED, "none")) }
            { for truth.iter().map(|q| dot(at(*q), 9.0, "none", TRUE)) }
            { for closed.iter().map(|q| cross(at(*q), LANDED)) }
            { for svd.iter().map(|q| dot(at(*q), 4.0, OTHER, "none")) }
        </svg>
    }
}

fn donor_plane(a: &Alignment) -> Html {
    let all: Vec<P2> = a.flat.iter().chain(&a.flat_wide).chain(&a.probe).copied().collect();
    let at = fit(&all);
    html! {
        <svg viewBox={format!("0 0 {W} {W}")} role="img" aria-label="the two donors in the plane and the two probe points">
            { for a.flat_wide.iter().map(|q| dot(at(*q), 7.0, "none", FITTED)) }
            { for a.flat.iter().map(|q| dot(at(*q), 5.0, FITTED, "none")) }
            { for a.probe.iter().map(|q| dot(at(*q), 5.0, TRUE, "none")) }
        </svg>
    }
}

fn worked(a: &Alignment) -> Html {
    let row = |k: usize| a.zc[k * 4..k * 4 + 4].iter().map(|x| show(*x)).collect::<Vec<_>>().join(", ");
    html! { <>
        <h3>{ "Worked in full: centering and the Frobenius norm" }{ mark(true) }</h3>
        { p("The document's first example: two coordinates of four facts, the rows 1, 2, 3, 4 and 10, 20, 30, 40.") }
        { p(&format!("The row means are mu = ({}, {}). Taking each row's mean from it, the centered rows are {} and {}. The sum of the squares of those eight numbers is {}, and its square root, the Frobenius norm of the centered table, is {}. Every number here is printed by the program (its mu, zc, squares and norm lines).",
            show(a.mu[0]), show(a.mu[1]), row(0), row(1), show(a.squares), show(a.norm))) }
    </> }
}

fn flat_section(a: &Alignment) -> Html {
    let rows: Vec<(&str, Vec<Cell>)> = FLAT_FITS.iter().zip(&a.flat_fits).map(|(n, (w, e))| (*n, vec![Cell::measured(show(*w)), Cell::measured(show(*e))])).collect();
    let fm = &a.flat_mapped;
    html! {
        <section class="space" id="plane">
            <h2>{ "The plane: the closed form against the SVD" }</h2>
            { p(&format!("The document's four donor points (filled gray, left), and a recipient that is them turned a quarter turn, scaled by {} and moved to (10, -4) (middle). The two blue points (left) are probes the fit never sees; the blue rings show where they belong in the recipient. A cross is where the two-dimensional closed form sends them; a green dot where the SVD fit does. On the right, a recipient that is a mirror image as well: there the donor is the open gray points, spread twice as far one way, because the document's four points spread equally both ways and a mirror image of them is equally far from every turn, which leaves the closed form no answer. In the table, |W - true W| is how far each fit's matrix (the scale times the rotation) lies from the one the recipient was made with, the Frobenius norm of their difference.", show(a.flat_scale))) }
            <div class="figure">
                <figure class="flat">{ donor_plane(a) }<figcaption>{ "The donors and the probes, constructed." }{ mark(false) }</figcaption></figure>
                <figure class="flat">
                    { plane("the turned recipient: its fitted points, where the probes belong, and where each fit sends them", &a.flat_b, &a.probe_b, &fm[0], &fm[1]) }
                    <figcaption>{ format!("The turned recipient: the closed form misses the probes by {}, the SVD fit by {}.", show(a.flat_fits[0].1), show(a.flat_fits[1].1)) }{ mark(true) }</figcaption>
                </figure>
                <figure class="flat">
                    { plane("the mirrored recipient: its fitted points, where the probes belong, and where each fit sends them", &a.flat_r, &a.probe_r, &fm[2], &fm[3]) }
                    <figcaption>{ format!("The mirrored recipient: the closed form misses by {}, the SVD fit by {}.", show(a.flat_fits[2].1), show(a.flat_fits[3].1)) }{ mark(true) }</figcaption>
                </figure>
            </div>
            <p class="note">{ "Gray: fitted points. Blue ring: where a probe belongs. Orange cross: the closed form's guess. Green dot: the SVD fit's guess." }</p>
            { comparison(&["|W - true W|", "error on the probes"], &rows, &[
                format!("On the turned recipient both find the turn: W off by {} and {}.", show(a.flat_fits[0].0), show(a.flat_fits[1].0)),
                format!("On the mirrored recipient the closed form, which only turns, is off by {}; the SVD fit, which can mirror, by {}.", show(a.flat_fits[2].0), show(a.flat_fits[3].0)),
            ]) }
        </section>
    }
}

/// The chosen case as a scene: the recipient's 18 fitted keys gray, its
/// 6 held-out keys blue, where the chosen map lands the donor's 6
/// orange, a red line from each landing to where it belongs.
fn case_scene(a: &Alignment, case: usize, map: usize) -> Scene {
    let c = &a.cases[case];
    let mut points: Vec<Point> = c.recipient[..18].iter().map(|q| Point { at: *q, color: FITTED.into(), label: String::new() }).collect();
    points.extend(c.recipient[18..].iter().enumerate().map(|(j, q)| Point { at: *q, color: TRUE.into(), label: format!("{}", 19 + j) }));
    points.extend(c.mapped[map].iter().map(|q| Point { at: *q, color: LANDED.into(), label: String::new() }));
    let segments = c.mapped[map].iter().zip(&c.recipient[18..]).map(|(m, t)| Segment { from: *m, to: *t, color: MISS.into(), arrow: false }).collect();
    Scene { points, segments, wires: vec![] }
}

fn chain_scene(a: &Alignment) -> Scene {
    let mut points: Vec<Point> = a.chain_truth.iter().enumerate().map(|(j, q)| Point { at: *q, color: TRUE.into(), label: format!("{}", 19 + j) }).collect();
    points.extend(a.chain_mapped.0.iter().map(|q| Point { at: *q, color: LANDED.into(), label: String::new() }));
    points.extend(a.chain_mapped.1.iter().map(|q| Point { at: *q, color: OTHER.into(), label: String::new() }));
    let segments = a.chain_mapped.0.iter().zip(&a.chain_truth).map(|(m, t)| Segment { from: *m, to: *t, color: MISS.into(), arrow: false }).collect();
    Scene { points, segments, wires: vec![] }
}

fn buttons(label: &str, names: &[&str], chosen: usize, pick: Callback<usize>) -> Html {
    html! {
        <div class="controls" role="group" aria-label={label.to_string()}>
            { for names.iter().enumerate().map(|(k, n)| {
                let pick = pick.clone();
                html! { <button class={classes!((chosen == k).then_some("on"))} onclick={Callback::from(move |_| pick.emit(k))} aria-pressed={if chosen == k { "true" } else { "false" }}>{ n.to_string() }</button> }
            }) }
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct CasesProps {
    a: std::rc::Rc<Alignment>,
}

#[function_component(Cases)]
fn cases(props: &CasesProps) -> Html {
    let a = &props.a;
    let case = use_state(|| 0usize);
    let map = use_state(|| 0usize);
    let before = use_state(|| None::<(usize, usize)>);
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let pick_case = { let (c, m, b) = (case.clone(), map.clone(), before.clone()); Callback::from(move |k: usize| { b.set(Some((*c, *m))); c.set(k); }) };
    let pick_map = { let (c, m, b) = (case.clone(), map.clone(), before.clone()); Callback::from(move |k: usize| { b.set(Some((*c, *m))); m.set(k); }) };
    let (c, m) = (*case, *map);
    let err = a.cases[c].errors[m];
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let change = match *before {
        Some((bc, bm)) if (bc, bm) != (c, m) => format!(
            "From {}, {} to {}, {}: {}.",
            CASES[bc], MAPS[bm], CASES[c], MAPS[m],
            lesson::narrate::moved("the error on the six held-out facts", a.cases[bc].errors[bm], err)
        ),
        _ => "Choose a recipient and a map; the sentence here then says how the error moved.".to_string(),
    };
    html! {
        <section class="space" id="cases">
            <h2>{ "Five recipients, four maps" }</h2>
            { p("The recipient's keys in three dimensions: its 18 fitted facts gray, its 6 held-out facts blue (numbered 19 to 24), where the chosen map lands the donor's keys for those 6 orange, and a red line from each landing to where it belongs. A short line is a fact carried over; no alignment shows where the donor's own keys sit.") }
            { buttons("the constructed recipient", &CASES, c, pick_case) }
            { buttons("the map from the donor's keys", &MAPS, m, pick_map) }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={case_scene(a, c, m)} angle={*angle} {turned} size={460.0}
                        label={format!("{}, mapped by {}: the recipient's keys and the landed held-out keys, turned {yaw} degrees round and {pitch} degrees toward you", CASES[c], MAPS[m])} />
                    <figcaption>{ format!("{}; {}. Error on the held-out facts: {}. Turned {yaw} degrees round and {pitch} degrees toward you. The keys are constructed; where they land is measured.", CASES[c], MAPS[m], show(err)) }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <p class="note">{ "Gray: the recipient's fitted keys. Blue, numbered: its held-out keys. Orange: where the map lands the donor's held-out keys. Red: the miss." }</p>
                    <p class="prose" role="status">{ change }</p>
                    { p(&format!("The key's scale here is {} and its rotation is {} from orthogonal (|R'R - I|).", show(a.cases[c].scale), show(a.cases[c].defect))) }
                    { p("Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
        </section>
    }
}

fn analysis(a: &Alignment) -> Html {
    let rows: Vec<(&str, Vec<Cell>)> = CASES.iter().zip(&a.cases).map(|(n, c)| (*n, c.errors.iter().map(|e| Cell::measured(show(*e))).collect())).collect();
    let e = |c: usize, m: usize| a.cases[c].errors[m];
    let sentences = vec![
        format!("A rotation and a scale: Plato's Key misses by {}, the least-squares scale by {}, ridge by {}, no alignment by {}. Ridge's small miss is its penalty, lambda = 1, shrinking the map; no alignment fits nothing.", show(e(0, 0)), show(e(0, 1)), show(e(0, 2)), show(e(0, 3))),
        format!("With noise of spread 0.3: Plato's Key misses by {}, the least-squares scale by {}, ridge by {}. Written before the run, from the post: the least-squares scale carries less over. {}", show(e(1, 0)), show(e(1, 1)), show(e(1, 2)), if e(1, 1) < e(1, 0) { "Here it misses by less than Plato's Key, so that prediction is not observed on this constructed case; the gap is small, on one draw of the noise and six facts." } else { "Here it misses by more than Plato's Key, as predicted." }),
        {
            let (ratio, least) = a.scales[1];
            let way = if least < ratio { "smaller than the ratio of spreads, as the post reports for real models" } else { "not smaller than the ratio of spreads, against what the post reports for real models" };
            format!("The scales themselves, with noise (the recipient was made with a scale of 2.5): the ratio of spreads is {}, the least-squares scale {}, {}.{}", show(ratio), show(least), way, if least > 2.5 && ratio > 2.5 { " Both lie above 2.5 here, the noise adding spread to the recipient, so the smaller one is the nearer: an underestimate only against the ratio of spreads, not against the true scale." } else { "" })
        },
        format!("A reflection: Plato's Key misses by {}; the SVD's U V' is a mirror here.", show(e(2, 0))),
        format!("A general linear map: Plato's Key misses by {}, ridge by {}. No turn and one scale can follow a stretch of 2.5, 1 and 0.3; ridge, with nine numbers to fit in place of four, can.", show(e(3, 0)), show(e(3, 2))),
        format!("A rank-deficient donor: the cross product's singular values are {}; the cut keeps {} of them, and the cut key misses by {}, its rotation {} from orthogonal: one direction dropped, the map orthogonal on the plane the donor spans (its factor of two columns semi-orthogonal).", a.rank_sing.iter().map(|s| show(*s)).collect::<Vec<_>>().join(", "), a.rank_cut, show(e(4, 0)), show(a.cases[4].defect)),
        format!("The same donor's map uncut, the third pair of singular vectors kept though its value is numerically zero (so that pair is arbitrary): it misses by {}, the cut key by {}, its rotation {} from orthogonal. The held-out facts lie in the plane, where the two maps agree; their W lie {} apart, the scale times the one direction the donor never spans. The cut decides only what a key off the plane is sent to: nothing, for the cut map; an arbitrary direction, for the uncut one.", show(a.uncut[1]), show(a.uncut[0]), show(a.uncut[2]), show(a.uncut[3])),
    ];
    html! { <>
        { comparison(&MAPS, &rows, &sentences) }
        { for text::ANALYSIS.iter().map(|s| p(s)) }
    </> }
}

fn sweep(a: &Alignment) -> Html {
    let h = 200.0;
    let top = a.sweep.iter().cloned().fold(0.0, f64::max).max(1.0);
    let bw = 40.0;
    html! {
        <section class="space" id="sweep">
            <h2>{ "Fewer directions: the map in the top k principal components" }</h2>
            { p("Six dimensions, 40 facts (30 fitted, 10 held out), the donor spread 3, 2, 1.2, 0.6, 0.3 and 0.1 along its axes, the recipient a turn of it scaled by 1.8 with noise of 0.05. The map is fitted in the top k principal directions of each side, the recipient's other directions left at its mean. Orange bars: the error on the held-out facts; gray bars: the share of the donor's spread its top k directions keep.") }
            <div class="figure">
                <figure class="flat">
                    <svg viewBox={format!("0 0 {} {}", 6.0 * 2.0 * bw + 60.0, h + 50.0)} role="img" aria-label="the error on the held-out facts and the share of variance kept, for k from 1 to 6">
                        { for (0..6).map(|k| {
                            let x = 40.0 + k as f64 * 2.0 * bw;
                            let he = h * a.sweep[k] / top;
                            let hk = h * a.kept[k] / top;
                            html! { <g>
                                <rect x={format!("{x:.1}")} y={format!("{:.1}", 10.0 + h - he)} width={format!("{:.1}", bw * 0.8)} height={format!("{he:.1}")} fill={LANDED} />
                                <rect x={format!("{:.1}", x + bw * 0.8)} y={format!("{:.1}", 10.0 + h - hk)} width={format!("{:.1}", bw * 0.8)} height={format!("{hk:.1}")} fill={FITTED} />
                                <text class="lbl" x={format!("{:.1}", x + bw * 0.5)} y={format!("{:.1}", h + 30.0)}>{ format!("k = {}", k + 1) }</text>
                            </g> }
                        }) }
                        <line class="wire" x1="35" y1={format!("{:.1}", 10.0 + h)} x2={format!("{:.1}", 6.0 * 2.0 * bw + 50.0)} y2={format!("{:.1}", 10.0 + h)} />
                    </svg>
                    <figcaption>{ "Bar heights to one scale, 0 at the line; the keys are constructed, the errors measured." }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <table class="numbers">
                        <tr><th>{ "k" }</th><th>{ "error" }</th><th>{ "share of variance kept" }</th></tr>
                        { for (0..6).map(|k| html! { <tr><td>{ k + 1 }</td><td>{ show(a.sweep[k]) }</td><td>{ show(a.kept[k]) }</td></tr> }) }
                    </table>
                    { p(&format!("From k = 1 to k = 6 the error {} from {} to {}, as the share of variance kept rose from {} to {} (the error is not expected to equal the share lost).", if a.sweep[5] < a.sweep[0] { "fell" } else { "rose" }, show(a.sweep[0]), show(a.sweep[5]), show(a.kept[0]), show(a.kept[5]))) }
                </figure>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ChainProps {
    a: std::rc::Rc<Alignment>,
}

#[function_component(Chain)]
fn chain(props: &ChainProps) -> Html {
    let a = &props.a;
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    html! {
        <section class="space" id="chain">
            <h2>{ "Chained maps: A to B to C against A to C" }</h2>
            { p("Three key sets: A the donor, B the noisy recipient above, C half of B turned in another plane with its own noise (0.2) and its mean at (3, 7, -1). The maps A to B and B to C, each fitted on the 18 facts, are composed into one; A to C is fitted directly. Blue: C's held-out keys. Orange: where the chain lands A's. Green: where A to C lands them.") }
            <div class="figure">
                <figure class="turning">
                    <Turning scene={chain_scene(a)} angle={*angle} {turned} size={420.0}
                        label={format!("C's held-out keys, the chain's landings and the direct map's, turned {yaw} degrees round and {pitch} degrees toward you")} />
                    <figcaption>{ format!("Turned {yaw} degrees round and {pitch} degrees toward you. Keys constructed; landings measured.") }{ mark(true) }</figcaption>
                </figure>
                <figure>
                    <table class="numbers">
                        <tr><td>{ "the composed map against the two applied in turn (absolute)" }</td><td>{ show(a.chain[0]) }</td></tr>
                        <tr><td>{ "the chain's error on C's held-out facts" }</td><td>{ show(a.chain[1]) }</td></tr>
                        <tr><td>{ "A to C's error" }</td><td>{ show(a.chain[2]) }</td></tr>
                        <tr><td>{ "how far the chain and A to C land apart, over C's spread" }</td><td>{ show(a.chain[3]) }</td></tr>
                    </table>
                    { p("The first number is an identity of algebra: composing two affine maps is applying them in turn, whatever the mean in between. The last is a measurement: two maps fitted separately need not agree, and here the chain and the direct map land close together.") }
                </figure>
            </div>
        </section>
    }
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
        { shell("Matrix", "mx:", "s_vd", "Every rotation on the page: the SVD of the cross product Y X', whose U V' is the Procrustes rotation; and the principal directions of the sweep.", "One-sided Jacobi on the rows of the matrix (or of its transpose, for a wide one); largest singular value first; a row of u for a singular value of 0 is 0.") }
        { shell("Matrix", "mx:", "s_olve", "Ridge's normal equations.", "Gaussian elimination with partial pivoting.") }
        { own("Kit", "kt:", "n_ormals", "Every constructed key set: seeded normal numbers in a table.", "Kit's seeded normal draw, shaped to rows by columns.") }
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
    let base = use_memo((), |_| run().map(std::rc::Rc::new));
    let src = program();
    let linker = Linker::of(&src);
    let body = match &*base {
        Err(e) => html! { <section class="panel"><p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p></section> },
        Ok(a) => html! { <>
            <section class="space" id="worked">{ worked(a) }</section>
            { flat_section(a) }
            <Cases a={a.clone()} />
            { sweep(a) }
            <Chain a={a.clone()} />
        </> },
    };
    let after = match &*base {
        Ok(a) => analysis(a),
        Err(_) => html! {},
    };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("platos-key".into())}>
        <header>{ header("Plato's Key: one rotation between two models' keys", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|s| p(s)) }
                <p class="links"><a href="?part=2">{ "Part 2: memory carried between two trained networks" }</a>{ " · " }<a href={POST}>{ "The Plato's Key post (Hazy Research, 2026-11-25)" }</a>{ " · " }<a href={DOCUMENT}>{ "The literate document this demo is built from: Plato's Key in X_eTaL (docs/platos-key.org)" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Rationale, "The idea: build the answer, then see which map finds it", html! { <>{ for text::RATIONALE.iter().map(|s| p(s)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|s| p(s)) }</> }) }
            { frame(INTUITION, "The intuition: two drawings of one city", html! { <>{ for text::INTUITION.iter().map(|s| p(s)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: center, rotate, scale", html! { <>{ for text::MATHEMATICS.iter().map(|s| p(s)) }</> }) }
            { frame(EXPERIMENT, "The experiment: constructed keys with known answers", html! { <>{ for text::EXPERIMENT.iter().map(|s| p(s)) }</> }) }
            { frame(RUN, "The run: each map fitted on 18 facts, measured on 6", html! { <>{ for text::RUN.iter().map(|s| p(s)) }</> }) }
            { body }
            { frame(ANALYSIS, "The analysis: the record of every case", after) }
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
                <h3>{ "The library functions behind the maps" }</h3>
                { library_asides() }
                <h3>{ "Every library function the program calls" }</h3>
                { functions(&src) }
                <h3>{ "The program" }</h3>
                { linker.block(&src) }
                <p class="links"><a href="../doc/demos-platos-key-platos-key.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
