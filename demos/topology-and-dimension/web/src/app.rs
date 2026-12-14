//! The page, on the shared teaching shell and turning view: the arc of
//! frames; the rings after each of a chosen model's maps, turning in
//! three dimensions (a fourth coordinate as the shade); each run's
//! measures beside the other models' on the same rings and seed; a run's
//! first epochs trained again beside its record; the comparison over
//! the seeds. Presentation only: every number and point is one X_eTaL
//! printed.

use std::rc::Rc;

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use microscope::turning::{Angle, Point, Scene, Turning};
use site::{comparison, functions, mark, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::model::{again, again_program, block, block_program, core, settings, settings_program, stages, states, Block, Settings, States, MODELS, RINGS, SEEDS};
use crate::text;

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

/// The names of model k's stages: the input, then each step or layer.
fn stage_names(k: usize) -> Vec<String> {
    (0..stages(k))
        .map(|j| match (k, j) {
            (_, 0) => "the input".to_string(),
            (3, j) => format!("after layer {j}"),
            (_, j) => format!("after step {j}"),
        })
        .collect()
}

/// Ring 1 blue, ring 2 orange; the fourth coordinate as the shade
/// (dark low, light high) when the model has one; a point the plane
/// reads wrongly at the end in red.
fn color(ring: usize, shade: Option<f64>, wrong: bool) -> String {
    if wrong {
        return "#e03131".into();
    }
    let light = shade.map_or(45.0, |t| 28.0 + 47.0 * t);
    let hue = if ring == 0 { 212.0 } else { 28.0 };
    format!("hsl({hue:.0}, 75%, {light:.0}%)")
}

fn scene(st: &States, k: usize, j: usize) -> Scene {
    let b = &st.blocks[j];
    let fourth = k == 2 || k == 3;
    let (lo, hi) = b.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[3]), hi.max(p[3])));
    let points = b
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let shade = (fourth && hi > lo).then(|| (p[3] - lo) / (hi - lo));
            Point { at: [p[0], p[1], p[2]], color: color(i / (b.len() / 2), shade, st.wrong[i]), label: String::new() }
        })
        .collect();
    Scene { points, segments: vec![], wires: vec![] }
}

#[derive(Properties, PartialEq)]
struct ViewProps {
    s: Rc<Settings>,
    blocks: Rc<Vec<Option<Block>>>,
}

#[function_component(RingsView)]
fn rings_view(props: &ViewProps) -> Html {
    // (rings, model, seed, stage), and the choice before for the sentence of change.
    let choice = use_state(|| (0usize, 1usize, 0usize, 10usize, None::<(usize, usize, usize)>));
    let (r, k, seed, stage, before) = *choice;
    let got = use_state(|| None::<((usize, usize, usize), Result<States, String>)>);
    {
        let got = got.clone();
        let want = (r, k, seed);
        let stale = got.as_ref().is_none_or(|(at, _)| *at != want);
        use_effect_with(want, move |_| {
            let timer = stale.then(|| Timeout::new(30, move || got.set(Some((want, states(want.0, want.1, want.2))))));
            move || drop(timer)
        });
    }
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let pick = |which: usize| {
        let c = choice.clone();
        Callback::from(move |v: usize| {
            let (r, k, seed, stage, _) = *c;
            let last = |k: usize| stages(k) - 1;
            let next = match which {
                0 => (v, k, seed, stage),
                1 => (r, v, seed, last(v)),
                2 => (r, k, v, stage),
                _ => (r, k, seed, v),
            };
            c.set((next.0, next.1, next.2, next.3.min(last(next.1)), Some((r, k, seed))));
        })
    };
    let ring_names: Vec<String> = RINGS.iter().map(|n| n.to_string()).collect();
    let model_names: Vec<String> = MODELS.iter().map(|n| n.to_string()).collect();
    let seed_names: Vec<String> = (1..=SEEDS).map(|i| format!("seed {i}")).collect();
    let names = stage_names(k);
    let here = |r: usize, k: usize, seed: usize| format!("{}, {}, seed {}", RINGS[r], MODELS[k], seed + 1);
    let blocks = &props.blocks;
    let measured = |r: usize| blocks[r].as_ref();
    let change = match (before, measured(r)) {
        (Some((br, bk, bs)), Some(b)) if (br, bk, bs) != (r, k, seed) => match measured(br) {
            Some(bb) => format!(
                "From {} to {}: {}; {}.",
                here(br, bk, bs), here(r, k, seed),
                lesson::narrate::moved("the accuracy on the whole rings", bb.run(bk, bs).whole, b.run(k, seed).whole),
                lesson::narrate::moved("the smallest Jacobian determinant", bb.run(bk, bs).det, b.run(k, seed).det)
            ),
            None => String::new(),
        },
        _ => "Choose the rings, a model and a seed; the sentence here then says how the accuracy on the whole rings and the smallest determinant moved.".to_string(),
    };
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    // The picture of the last run carried through, kept on screen (and
    // its turning view with it) while the chosen one is being carried.
    let waiting = got.as_ref().is_none_or(|(at, _)| *at != (r, k, seed));
    let picture = match &*got {
        Some(((pr, pk, ps), Ok(st))) => {
            let (pr, pk, ps) = (*pr, *pk, *ps);
            let j = if waiting { st.blocks.len() - 1 } else { stage.min(st.blocks.len() - 1) };
            let shown = stage_names(pk);
            let wrong = st.wrong.iter().filter(|w| **w).count();
            html! {
                <figure class="turning">
                    <Turning scene={scene(st, pk, j)} angle={*angle} {turned} size={460.0}
                        label={format!("{}: the whole rings {}, every fifth point, turned {yaw} degrees round and {pitch} degrees toward you", here(pr, pk, ps), shown[j])} />
                    <figcaption>{ format!("{}, {}: 200 points of the whole rings (every fifth); {wrong} of them read wrongly by the plane at the end, in red. Turned {yaw} degrees round and {pitch} degrees toward you.", here(pr, pk, ps), shown[j]) }{ mark(true) }</figcaption>
                </figure>
            }
        }
        Some((_, Err(e))) => html! { <p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p> },
        None => html! { <p class="note">{ "The picture follows when it has run." }</p> },
    };
    // Always in its place, so that the picture after it is never rebuilt.
    let carrying = if waiting { format!("X_eTaL is running: carrying {} through its maps; the picture shows the run before until then.", here(r, k, seed)) } else { String::new() };
    let table = measured(r).map(|b| {
        let read: Vec<(&str, Vec<Cell>)> = MODELS
            .iter()
            .enumerate()
            .map(|(m, n)| {
                let x = b.run(m, seed);
                (*n, vec![Cell::measured(show(x.held)), Cell::measured(show(x.whole)), Cell::measured(count(x.wrong)), Cell::analytical(count(props.s.sizes[m]))])
            })
            .collect();
        let maps: Vec<(&str, Vec<Cell>)> = MODELS
            .iter()
            .enumerate()
            .map(|(m, n)| {
                let x = b.run(m, seed);
                (*n, map_cells(m, x.det, x.folded, x.bound))
            })
            .collect();
        html! { <>
            <h3>{ format!("What each model read: {}, seed {}", RINGS[r], seed + 1) }</h3>
            { comparison(&["held-out accuracy", "whole rings' accuracy", "whole rings' points wrong, of 1000", "numbers trained"], &read, &[
                "Each model trained on the same points, from its own seeded start.".to_string(),
            ]) }
            <h3>{ "How near each model's maps came to losing a direction" }</h3>
            { comparison(&["smallest Jacobian determinant", "share of points at or below 0", "bound s |W1| |W2|"], &maps, &[
                MAPS_NOTE.to_string(),
            ]) }
        </> }
    });
    html! {
        <section class="space" id="rings">
            <h2>{ "The rings, map by map" }</h2>
            { p("Choose the rings, a model, a seed and a stage: the picture shows the whole rings after that many of the model's maps, the first three coordinates turning in three dimensions. Ring 1 is blue, ring 2 orange. Where the model has a fourth coordinate (the flow in four dimensions, the ReLU network) it is the shade, dark for its lowest value in the picture and light for its highest.") }
            { buttons("the rings", &ring_names, r, pick(0)) }
            { buttons("the model", &model_names, k, pick(1)) }
            { buttons("the seed", &seed_names, seed, pick(2)) }
            { buttons("the stage", &names, stage, pick(3)) }
            <p class="note" role="status">{ carrying }</p>
            <div class="figure">
                { picture }
                <figure>
                    <p class="note">{ "Blue: ring 1. Orange: ring 2. Red: a point the plane reads wrongly at the end. Shade: the fourth coordinate, where there is one." }</p>
                    <p class="prose" role="status">{ change }</p>
                    { p("Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
            { for table }
            <Again r={r} k={k} seed={seed} />
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct AgainProps {
    r: usize,
    k: usize,
    seed: usize,
}

const EPOCHS_AGAIN: usize = 20;

/// A run's first epochs trained again in the browser, beside its record.
#[function_component(Again)]
fn again_view(props: &AgainProps) -> Html {
    let (r, k, seed) = (props.r, props.k, props.seed);
    let result = use_state(|| None::<((usize, usize, usize), Result<(Vec<f64>, f64), String>)>);
    let busy = use_state(|| false);
    let start = {
        let (result, busy) = (result.clone(), busy.clone());
        Callback::from(move |_| {
            busy.set(true);
            let (result, busy) = (result.clone(), busy.clone());
            Timeout::new(30, move || {
                result.set(Some(((r, k, seed), again(r, k, seed, EPOCHS_AGAIN))));
                busy.set(false);
            })
            .forget();
        })
    };
    let said = match &*result {
        _ if *busy => format!("X_eTaL is running: training the run again for {EPOCHS_AGAIN} epochs..."),
        Some(((rr, rk, rs), Ok((losses, gap)))) => format!(
            "{}, {}, seed {}: trained again here for {EPOCHS_AGAIN} epochs from the same start, the loss went from {} to {}; {}.",
            RINGS[*rr], MODELS[*rk], rs + 1, show(losses[0]), show(losses[EPOCHS_AGAIN]),
            if *gap == 0.0 { "every one of the 21 losses equal to the record to the last digit".to_string() } else { format!("differing from the record by at most {}", show(*gap)) }
        ),
        Some((_, Err(e))) => format!("X_eTaL stopped: {e}"),
        None => "Train the chosen run again in your browser for its first 20 epochs; X_eTaL then sets its losses beside the record's.".to_string(),
    };
    html! {
        <div class="redo">
            <div class="controls" role="group" aria-label="train again">
                <button onclick={start} disabled={*busy}>{ format!("Train again: {}, seed {}", MODELS[k], seed + 1) }</button>
            </div>
            <p class="prose" role="status">{ said }</p>
        </div>
    }
}

fn analysis(s: &Settings, blocks: &[Option<Block>]) -> Html {
    let tables = blocks.iter().enumerate().filter_map(|(r, b)| b.as_ref().map(|b| (r, b))).map(|(r, b)| {
        let read: Vec<(&str, Vec<Cell>)> = MODELS
            .iter()
            .enumerate()
            .map(|(m, n)| {
                let x = &b.summaries[m];
                (*n, vec![
                    Cell::measured(format!("{} ({} to {})", show(x.held[0]), show(x.held[1]), show(x.held[2]))),
                    Cell::measured(format!("{} ({} to {})", show(x.whole[0]), show(x.whole[1]), show(x.whole[2]))),
                    Cell::measured(format!("{} to {}", count(x.wrong[0]), count(x.wrong[1]))),
                    Cell::measured(count(x.clean)),
                ])
            })
            .collect();
        let maps: Vec<(&str, Vec<Cell>)> = MODELS
            .iter()
            .enumerate()
            .map(|(m, n)| {
                let x = &b.summaries[m];
                (*n, map_cells(m, x.det, x.folded, x.bound))
            })
            .collect();
        let flow = &b.summaries[1];
        let sentences = [
            format!(
                "On {} the whole rings were read without one point wrong on {} of 5 seeds by the plane alone, {} by the flow in three dimensions, {} by the flow in four, {} by the ReLU network.",
                RINGS[r], count(b.summaries[0].clean), count(flow.clean), count(b.summaries[2].clean), count(b.summaries[3].clean)
            ),
            format!(
                "The flow in three dimensions: whole rings' accuracy {} to {}, its smallest determinant {} and its bound at most {}{}.",
                show(flow.whole[1]), show(flow.whole[2]), show(flow.det), show(flow.bound),
                if flow.bound >= 1.0 { " (above 1, so the bound does not guarantee that every step is one-to-one everywhere)" } else { "" }
            ),
        ];
        html! { <>
            <h3>{ format!("{}: over the five seeds", ["The rings linked", "The rings apart"][r]) }</h3>
            { comparison(&["held-out accuracy, mean (smallest to largest)", "whole rings' accuracy, mean (smallest to largest)", "whole rings' points wrong, fewest to most", "seeds with none wrong, of 5"], &read, &sentences[..1]) }
            { comparison(&["smallest Jacobian determinant, any seed", "largest share of points at or below 0", "largest bound s |W1| |W2|"], &maps, &sentences[1..]) }
        </> }
    });
    html! { <>
        { p(&format!("Numbers trained (counted from the models' shapes, analytical): the plane alone {}, the flow in three dimensions {}, the flow in four {}, the ReLU network {}. Each trained by Adam at the rate {} for {} epochs.", count(s.sizes[0]), count(s.sizes[1]), count(s.sizes[2]), count(s.sizes[3]), s.rate, count(s.epochs))) }
        { for tables }
        { for text::ANALYSIS.iter().map(|t| p(t)) }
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
    // The settings at once; the linked rings' 20 runs measured after the
    // page is drawn, then the rings apart.
    let set = use_state(|| None::<Result<Rc<Settings>, String>>);
    let blocks = use_state(|| Rc::new(vec![None::<Block>, None]));
    let failed = use_state(|| None::<String>);
    {
        let (set, blocks, failed) = (set.clone(), blocks.clone(), failed.clone());
        let r = match (&*set, blocks[0].is_some(), blocks[1].is_some()) {
            (None, _, _) => Some(None),
            (Some(Ok(_)), false, _) => Some(Some(0)),
            (Some(Ok(_)), true, false) => Some(Some(1)),
            _ => None,
        };
        use_effect_with((set.is_some(), blocks[0].is_some(), blocks[1].is_some(), failed.is_some()), move |_| {
            let timer = r.filter(|_| failed.is_none()).map(|r| {
                Timeout::new(60, move || match r {
                    None => set.set(Some(settings().map(Rc::new))),
                    Some(r) => match block(r) {
                        Ok(b) => {
                            let mut v = (*blocks).as_ref().clone();
                            v[r] = Some(b);
                            blocks.set(Rc::new(v));
                        }
                        Err(e) => failed.set(Some(e)),
                    },
                })
            });
            move || drop(timer)
        });
    }
    let src = format!("{}{}", block_program(0), &settings_program()[core().len()..]);
    let states_tail = crate::model::states_program(0, 1, 0)[core().len()..].to_string();
    let again_tail = again_program(0, 1, 0, EPOCHS_AGAIN)[core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{states_tail}{again_tail}"));
    let status = match (&*set, &*failed) {
        (_, Some(e)) | (Some(Err(e)), _) => format!("X_eTaL stopped: {e}"),
        (None, _) => "X_eTaL is running: reading the settings...".to_string(),
        _ if blocks[1].is_some() => "Both sets of rings measured: the 40 runs read from their records.".to_string(),
        _ if blocks[0].is_some() => "The linked rings' 20 runs measured; X_eTaL is running on the rings apart...".to_string(),
        _ => "X_eTaL is running: reading the linked rings' 20 runs and measuring them on the whole rings...".to_string(),
    };
    let (body, after) = match &*set {
        Some(Ok(s)) if blocks[0].is_some() => (html! { <RingsView s={s.clone()} blocks={(*blocks).clone()} /> }, analysis(s, &blocks)),
        _ => (html! {}, html! {}),
    };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("topology-and-dimension".into())}>
        <header>{ header("Topology and dimension: can a flow unlink two rings?", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|t| p(t)) }
                <p class="links"><a href="?part=2">{ "Part 2: does a network's data flow like Ricci flow?" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Rationale, "The idea: what an invertible map cannot do", html! { <>{ for text::RATIONALE.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|t| p(t)) }</> }) }
            { frame(INTUITION, "The intuition: two linked rubber rings", html! { <>{ for text::INTUITION.iter().map(|t| p(t)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: four maps, one plane", html! { <>{ for text::MATHEMATICS.iter().map(|t| p(t)) }</> }) }
            { frame(EXPERIMENT, "The experiment: the same rings for every model", html! { <>{ for text::EXPERIMENT.iter().map(|t| p(t)) }</> }) }
            { frame(RUN, "The run: 40 trainings, offline, measured here", html! { <>
                { for text::RUN.iter().map(|t| p(t)) }
                <pre class="note">{ crate::model::RUNS }</pre>
            </> }) }
            <section class="panel"><p class="notice" role="status">{ status }</p></section>
            { body }
            { frame(ANALYSIS, "The analysis: what each model read", after) }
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
                { p("The line for the rings apart is the same with u:b_lock 0. For the picture of one run (here the linked rings, the flow in three dimensions, seed 1; the buttons choose the numbers):") }
                { linker.block(&states_tail) }
                { p("And to train it again for its first 20 epochs:") }
                { linker.block(&again_tail) }
                <p class="links"><a href="../doc/demos-topology-and-dimension-topology-and-dimension.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}

/// The plane alone has no map: its determinant is the identity's by
/// definition, and it has no flow to bound, so those cells are marked
/// analytical, not measured.
fn map_cells(m: usize, det: f64, folded: f64, bound: f64) -> Vec<Cell> {
    if m == 0 {
        return vec![Cell::analytical(show(det)), Cell::analytical(show(folded)), Cell::analytical("none")];
    }
    vec![Cell::measured(show(det)), Cell::measured(show(folded)), if bound < 0.0 { Cell::analytical("none") } else { Cell::measured(show(bound)) }]
}

const MAPS_NOTE: &str = "The smallest determinant is taken over every point of the whole rings and every step (for the ReLU network, both layers; its first layer, three coordinates to four, gives a volume factor, 0 or above). The plane alone has no map: its determinant is the identity's, 1, by definition. A smallest value of 1.0000 means that no step shrank volume at any point measured: where the field's units are saturated a step changes volume hardly at all, and elsewhere it swelled it. The ReLU network's share at or below 0 is large because at almost every point some unit is off, so its map flattens a direction there: that flattening is what frees it from the argument, not a failure.";
