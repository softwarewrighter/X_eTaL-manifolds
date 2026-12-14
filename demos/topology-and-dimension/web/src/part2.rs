//! Part 2's page (opened at ?part=2): the arc of frames; a chosen
//! network's layer drawn as its neighborhood graph, turning in three
//! dimensions; that network's graphs layer by layer from the record,
//! measured again in the browser on request; the record of all 90 as
//! comparison tables. Presentation only: every number, point and edge
//! is one X_eTaL printed.

use std::rc::Rc;

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use microscope::turning::{Angle, Point, Scene, Segment, Turning};
use site::{comparison, functions, mark, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::graphs::{again, again_program, block, block_program, core, picture, picture_program, Block, Picture, CONDITIONS, DATA, KS, LAYERS, SEEDS};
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

fn layer_name(l: usize) -> String {
    if l == 0 { "the input".to_string() } else { format!("after layer {l}") }
}

/// Class 1 blue, class 2 orange; the vertex's curvature as the shade
/// (dark for the lowest in the picture, light for the highest).
fn color(class: usize, shade: f64) -> String {
    let hue = if class == 0 { 212.0 } else { 28.0 };
    format!("hsl({hue:.0}, 75%, {:.0}%)", 28.0 + 47.0 * shade)
}

fn scene(pic: &Picture, classes: &[usize]) -> Scene {
    let (lo, hi) = pic.curvature.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
    let points = pic
        .points
        .iter()
        .zip(&pic.curvature)
        .zip(classes)
        .map(|((at, c), k)| Point { at: *at, color: color(*k, if hi > lo { (c - lo) / (hi - lo) } else { 0.5 }), label: String::new() })
        .collect();
    let segments = pic
        .edges
        .iter()
        .map(|(i, j)| Segment {
            from: pic.points[*i],
            to: pic.points[*j],
            color: if classes[*i] != classes[*j] { "#e03131".into() } else { "#adb5bd".into() },
            arrow: false,
        })
        .collect();
    Scene { points, segments, wires: vec![] }
}

#[derive(Properties, PartialEq)]
struct ViewProps {
    blocks: Rc<Vec<Option<Block>>>,
}

type Choice = (usize, usize, usize, usize, usize);

#[function_component(GraphView)]
fn graph_view(props: &ViewProps) -> Html {
    // (data set, condition, seed, k, layer), and the choice before for the sentence of change.
    let choice = use_state(|| ((0usize, 0usize, 0usize, 0usize, 6usize), None::<Choice>));
    let ((d, c, seed, k, l), before) = *choice;
    let got = use_state(|| None::<(Choice, Result<Picture, String>)>);
    {
        let got = got.clone();
        let want = (d, c, seed, k, l);
        let stale = got.as_ref().is_none_or(|(at, _)| *at != want);
        use_effect_with(want, move |_| {
            let timer = stale.then(|| Timeout::new(30, move || got.set(Some((want, picture(want.0, want.1, want.2, want.3, want.4))))));
            move || drop(timer)
        });
    }
    let angle = use_state(|| Angle { yaw: 0.6, pitch: 0.35 });
    let turned = { let s = angle.clone(); Callback::from(move |n: Angle| s.set(n)) };
    let pick = |which: usize| {
        let ch = choice.clone();
        Callback::from(move |v: usize| {
            let (now, _) = *ch;
            let (d, c, seed, k, l) = now;
            let next = match which { 0 => (v, c, seed, k, l), 1 => (d, v, seed, k, l), 2 => (d, c, v, k, l), 3 => (d, c, seed, v, l), _ => (d, c, seed, k, v) };
            ch.set((next, Some(now)));
        })
    };
    let data_names: Vec<String> = DATA.iter().map(|n| n.to_string()).collect();
    let condition_names: Vec<String> = CONDITIONS.iter().map(|n| n.to_string()).collect();
    let seed_names: Vec<String> = (1..=SEEDS).map(|i| format!("seed {i}")).collect();
    let k_names: Vec<String> = KS.iter().map(|k| format!("k = {k}")).collect();
    let layer_names: Vec<String> = (0..LAYERS).map(layer_name).collect();
    let here = |(d, c, seed, k, _): Choice| format!("{}, {}, seed {}, k = {}", DATA[d], CONDITIONS[c], seed + 1, KS[k]);
    let blocks = &props.blocks;
    let change = match (before, blocks[d].as_ref()) {
        (Some(b), Some(now)) if (b.0, b.1, b.2, b.3) != (d, c, seed, k) => match blocks[b.0].as_ref() {
            Some(bb) => format!(
                "From {} to {}: {}; {}.",
                here(b), here((d, c, seed, k, l)),
                lesson::narrate::moved("the coefficient", bb.graphs(b.1, b.3, b.2).coefficient, now.graphs(c, k, seed).coefficient),
                lesson::narrate::moved("the share of edges between the classes after the last layer", bb.graphs(b.1, b.3, b.2).layers[6][2], now.graphs(c, k, seed).layers[6][2])
            ),
            None => String::new(),
        },
        (Some(b), Some(now)) if b.4 != l => {
            let g = now.graphs(c, k, seed);
            format!(
                "From {} to {}: {}; {}.",
                layer_name(b.4), layer_name(l),
                lesson::narrate::moved("the share of edges between the classes", g.layers[b.4][2], g.layers[l][2]),
                lesson::narrate::moved("the mean curvature", g.layers[b.4][3], g.layers[l][3])
            )
        }
        _ => "Choose a data set, a condition, a seed, k and a layer; the sentence here then says how the measures moved.".to_string(),
    };
    let (yaw, pitch) = ((angle.yaw.to_degrees().round() as i32).rem_euclid(360), angle.pitch.to_degrees().round() as i32);
    let waiting = got.as_ref().is_none_or(|(at, _)| *at != (d, c, seed, k, l));
    let picture_html = match &*got {
        Some((at, Ok(pic))) => {
            let classes = &pic.classes;
            let between = pic.edges.iter().filter(|(i, j)| classes[*i] != classes[*j]).count();
            html! {
                <figure class="turning">
                    <Turning scene={scene(pic, classes)} angle={*angle} {turned} size={460.0}
                        label={format!("{}, {}: the 100 training points and their graph, turned {yaw} degrees round and {pitch} degrees toward you", here(*at), layer_name(at.4))} />
                    <figcaption>{ format!("{}, {}: the 100 training points in their top three principal directions, and the {} edges of their graph ({between} between the classes, in red). Turned {yaw} degrees round and {pitch} degrees toward you.", here(*at), layer_name(at.4), pic.edges.len()) }{ mark(true) }</figcaption>
                </figure>
            }
        }
        Some((_, Err(e))) => html! { <p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p> },
        None => html! { <p class="note">{ "The picture follows when it has run." }</p> },
    };
    let carrying = if waiting { format!("X_eTaL is running: carrying the points of {} through the network and building the graph {}; the picture shows the one before until then.", here((d, c, seed, k, l)), layer_name(l)) } else { String::new() };
    let worked = match &*got {
        Some((at, Ok(pic))) if pic.worked.len() == 6 => {
            let w = &pic.worked;
            format!(
                "One curvature in full ({}, {}): point 1 has {} edges, its lowest-numbered neighbor, point {}, has {}, and {} points are joined to both, so the edge between them has Forman curvature 4 - {} - {} + 3 x {} = {} (the program's curvature function gives {}).",
                here(*at), layer_name(at.4), count(w[1]), count(w[0]), count(w[2]), count(w[3]), count(w[1]), count(w[2]), count(w[3]), show(w[4]), show(w[5])
            )
        }
        _ => String::new(),
    };
    let tables = blocks[d].as_ref().map(|b| {
        let g = b.graphs(c, k, seed);
        let rows: Vec<(String, Vec<Cell>)> = (0..LAYERS)
            .map(|j| {
                let r = g.layers[j];
                (layer_name(j), vec![
                    Cell::measured(format!("{} and {}", count(r[0]), count(r[1]))),
                    Cell::measured(show(r[2])),
                    Cell::measured(show(r[3])),
                    Cell::measured(if j < LAYERS - 1 { show(g.eta[j]) } else { "no next layer".to_string() }),
                ])
            })
            .collect();
        let rows: Vec<(&str, Vec<Cell>)> = rows.iter().map(|(n, c)| (n.as_str(), c.clone())).collect();
        let net = b.net(c, seed);
        let nets: Vec<(&str, Vec<Cell>)> = vec![("this network", vec![
            Cell::measured(show(net.train)), Cell::measured(show(net.held)), Cell::measured(show(net.own)), Cell::measured(show(net.loss)),
            Cell::measured(show(g.coefficient)), Cell::measured(show(g.negative)), Cell::measured(count(g.kept)),
        ])];
        html! { <>
            <h3>{ format!("Layer by layer: {}", here((d, c, seed, k, l))) }</h3>
            { comparison(&["pieces of class 1 and of class 2", "share of edges between the classes", "mean vertex curvature", "mean expansion eta at the next layer (hops)"], &rows, &[
                "Read from the record of this network's graphs, measured by the program offline; measure it again below.".to_string(),
            ]) }
            <h3>{ "What this network learned, and its coefficient" }</h3>
            { comparison(&["accuracy, training points (true labels)", "accuracy, held out", "accuracy on the labels it was trained on", "loss at the end", "Ricci-flow coefficient, mean", "share of points below 0", "points kept, of 100"], &nets, &[
                "An untrained network was trained on nothing: its accuracy is what its seeded start gives, and its loss is the start's.".to_string(),
            ]) }
        </> }
    });
    html! {
        <section class="space" id="graphs">
            <h2>{ "The graph, layer by layer" }</h2>
            { p("Choose a data set, a condition, a seed, k and a layer: the picture shows the 100 training points where that network has carried them, in the layer's top three principal directions (for drawing only: the graph is built in all eight coordinates), joined by the edges of their k-nearest-neighbor graph. Class 1 is blue, class 2 orange; the shade is the point's curvature, dark for the lowest in the picture and light for the highest. An edge between the classes is red.") }
            { buttons("the data set", &data_names, d, pick(0)) }
            { buttons("the condition", &condition_names, c, pick(1)) }
            { buttons("the seed", &seed_names, seed, pick(2)) }
            { buttons("k", &k_names, k, pick(3)) }
            { buttons("the layer", &layer_names, l, pick(4)) }
            <p class="note" role="status">{ carrying }</p>
            <div class="figure">
                { picture_html }
                <figure>
                    <p class="note">{ "Blue: class 1. Orange: class 2. Shade: the point's Forman curvature. Gray: an edge within a class. Red: an edge between the classes." }</p>
                    <p class="prose" role="status">{ change }</p>
                    <p class="prose">{ worked }</p>
                    { p("Drag the picture, use the arrow keys once it has the focus, or swipe, to turn it; turning changes no number.") }
                </figure>
            </div>
            { for tables }
            <Again d={d} c={c} seed={seed} k={k} blocks={props.blocks.clone()} />
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct AgainProps {
    d: usize,
    c: usize,
    seed: usize,
    k: usize,
    blocks: Rc<Vec<Option<Block>>>,
}

/// One network's graphs measured again in the browser, beside its record.
#[function_component(Again)]
fn again_view(props: &AgainProps) -> Html {
    let (d, c, seed, k) = (props.d, props.c, props.seed, props.k);
    let result = use_state(|| None::<((usize, usize, usize, usize), Result<(crate::graphs::Graphs, f64), String>)>);
    let busy = use_state(|| false);
    let start = {
        let (result, busy) = (result.clone(), busy.clone());
        Callback::from(move |_| {
            busy.set(true);
            let (result, busy) = (result.clone(), busy.clone());
            Timeout::new(30, move || {
                result.set(Some(((d, c, seed, k), again(d, c, seed, k))));
                busy.set(false);
            })
            .forget();
        })
    };
    let said = match &*result {
        _ if *busy => "X_eTaL is running: building the seven graphs again and measuring them (some seconds)...".to_string(),
        Some(((rd, rc, rs, rk), Ok((g, gap)))) => format!(
            "{}, {}, seed {}, k = {}: measured again here, the coefficient {} with {} of 100 points kept; {}.",
            DATA[*rd], CONDITIONS[*rc], rs + 1, KS[*rk], show(g.coefficient), count(g.kept),
            if *gap == 0.0 { "every one of the 37 numbers equal to the record to the last digit".to_string() } else { format!("differing from the record by at most {}", show(*gap)) }
        ),
        Some((_, Err(e))) => format!("X_eTaL stopped: {e}"),
        None => "Measure the chosen network's seven graphs again in your browser; X_eTaL then sets the 37 numbers beside the record's.".to_string(),
    };
    html! {
        <div class="redo">
            <div class="controls" role="group" aria-label="measure again">
                <button onclick={start} disabled={*busy}>{ format!("Measure again: {}, {}, seed {}, k = {}", DATA[d], CONDITIONS[c], seed + 1, KS[k]) }</button>
            </div>
            <p class="prose" role="status">{ said }</p>
        </div>
    }
}

fn analysis(blocks: &[Option<Block>]) -> Html {
    let tables = blocks.iter().enumerate().filter_map(|(d, b)| b.as_ref().map(|b| (d, b))).map(|(d, b)| {
        let coef: Vec<(&str, Vec<Cell>)> = CONDITIONS
            .iter()
            .enumerate()
            .map(|(c, n)| {
                (*n, (0..3).map(|k| {
                    let x = &b.summaries[k].conditions[c];
                    Cell::measured(format!("{} ({} to {})", show(x.mean), show(x.least), show(x.most)))
                }).collect())
            })
            .collect();
        let shape: Vec<(&str, Vec<Cell>)> = CONDITIONS
            .iter()
            .enumerate()
            .map(|(c, n)| {
                let x = &b.summaries[0].conditions[c];
                let z = &b.summaries[2].conditions[c];
                (*n, vec![
                    Cell::measured(show(x.negative)),
                    Cell::measured(format!("{} at the input, {} at the end", show(x.pieces_first), show(x.pieces_last))),
                    Cell::measured(format!("{} at the input, {} at the end", show(z.pieces_first), show(z.pieces_last))),
                    Cell::measured(show(x.cut_last)),
                    Cell::measured(show(x.kept)),
                ])
            })
            .collect();
        let sentences = vec![
            format!(
                "Seed by seed, the trained network's coefficient is below the untrained one's on {}, {} and {} of the 5 seeds (k = 5, 10, 20), and below the shuffled one's on {}, {} and {}.",
                count(b.summaries[0].below_untrained), count(b.summaries[1].below_untrained), count(b.summaries[2].below_untrained),
                count(b.summaries[0].below_shuffled), count(b.summaries[1].below_shuffled), count(b.summaries[2].below_shuffled)
            ),
            format!(
                "From k = 5 to k = 20 the trained coefficient moves from {} to {}; from untrained to trained at k = 5 it moves from {} to {}.",
                show(b.summaries[0].conditions[0].mean), show(b.summaries[2].conditions[0].mean), show(b.summaries[0].conditions[1].mean), show(b.summaries[0].conditions[0].mean)
            ),
        ];
        html! { <>
            <h3>{ format!("{}: the coefficient over the five seeds, mean (smallest to largest)", DATA[d]) }</h3>
            { comparison(&["k = 5", "k = 10", "k = 20"], &coef, &sentences) }
            <h3>{ format!("{}: the shape, mean of the five seeds", DATA[d]) }</h3>
            { comparison(&["share of points below 0 (k = 5)", "pieces of the two classes, added (k = 5)", "pieces, added (k = 20)", "share of edges between the classes at the end (k = 5)", "points kept, of 100 (k = 5)"], &shape, &[
                "Two pieces means each class in one piece.".to_string(),
            ]) }
        </> }
    });
    html! { <>
        { for tables }
        { for text::ANALYSIS.iter().map(|t| p(t)) }
    </> }
}

#[function_component(Part2)]
pub fn part2() -> Html {
    // The roll's records first, after the page is drawn, then the rings'.
    let blocks = use_state(|| Rc::new(vec![None::<Block>, None]));
    let failed = use_state(|| None::<String>);
    {
        let (blocks, failed) = (blocks.clone(), failed.clone());
        let next = (0..2).find(|d| blocks[*d].is_none());
        use_effect_with((blocks[0].is_some(), blocks[1].is_some(), failed.is_some()), move |_| {
            let timer = next.filter(|_| failed.is_none()).map(|d| {
                Timeout::new(60, move || match block(d) {
                    Ok(b) => {
                        let mut v = (*blocks).as_ref().clone();
                        v[d] = Some(b);
                        blocks.set(Rc::new(v));
                    }
                    Err(e) => failed.set(Some(e)),
                })
            });
            move || drop(timer)
        });
    }
    let src = block_program(1);
    let picture_tail = picture_program(1, 1, 1, 1, 7)[core().len()..].to_string();
    let again_tail = again_program(1, 1, 1, 1)[core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{picture_tail}{again_tail}"));
    let status = match &*failed {
        Some(e) => format!("X_eTaL stopped: {e}"),
        None if blocks[1].is_some() => "Both data sets read: the 30 networks (20 trained, 10 of them on shuffled labels, and 10 untrained) and their 90 sets of graphs, from their records.".to_string(),
        None if blocks[0].is_some() => "The Swiss roll's 15 networks read; X_eTaL is running on the rings...".to_string(),
        None => "X_eTaL is running: reading the Swiss roll's 15 networks and their graphs...".to_string(),
    };
    let settings = blocks[0].as_ref().map(|b| {
        let s = &b.settings;
        p(&format!(
            "The settings, as the program has them: {} points per data set (half trained on), {} layers of {} units, Adam at the rate {} for {} epochs, k = {}, {} and {}; {} numbers in the network, {} of them trained.",
            count(s[0]), count(s[1]), count(s[2]), s[3], count(s[4]), count(s[5]), count(s[6]), count(s[7]), count(s[8]), count(s[9])
        ))
    });
    let body = if blocks[0].is_some() { html! { <GraphView blocks={(*blocks).clone()} /> } } else { html! {} };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("topology-and-dimension".into())}>
        <header>{ header("Topology and dimension, part 2: does a network's data flow like Ricci flow?", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|t| p(t)) }
                <p class="links"><a href="./">{ "Part 1: can a flow unlink two rings?" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Rationale, "The idea: a measure beside its controls", html! { <>{ for text::RATIONALE.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|t| p(t)) }</> }) }
            { frame(INTUITION, "The intuition: a crowd holding hands", html! { <>{ for text::INTUITION.iter().map(|t| p(t)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: a graph per layer, a curvature per edge", html! { <>{ for text::MATHEMATICS.iter().map(|t| p(t)) }</> }) }
            { frame(EXPERIMENT, "The experiment: two data sets, three conditions, three k", html! { <>
                { for text::EXPERIMENT.iter().map(|t| p(t)) }
                { for settings }
            </> }) }
            { frame(RUN, "The run: 20 trainings, 10 untrained starts and 90 sets of graphs, offline, read back here", html! { <>
                { for text::RUN.iter().map(|t| p(t)) }
                <pre class="note">{ crate::graphs::RUNS }</pre>
            </> }) }
            <section class="panel"><p class="notice" role="status">{ status }</p></section>
            { body }
            { frame(ANALYSIS, "The analysis: the coefficient beside its controls", analysis(&blocks)) }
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
                { p("The line for the rings is the same with u:b_lock 2. For the picture of one layer (here the Swiss roll, trained, seed 1, k = 5, after the last layer; the buttons choose the numbers):") }
                { linker.block(&picture_tail) }
                { p("And to measure one network's graphs again:") }
                { linker.block(&again_tail) }
                <p class="links"><a href="../doc/demos-topology-and-dimension-topology-graphs.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
