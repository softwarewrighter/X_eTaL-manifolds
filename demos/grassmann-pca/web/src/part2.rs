//! Part 2's page (opened at ?part=2): the arc of frames; the distance
//! to the answer by sample for the four steps, at the chosen rate, gap
//! and start; any run redone in the browser beside its record; the
//! record of all 120 runs as comparison tables. Presentation only:
//! every number and curve is one X_eTaL printed.

use std::rc::Rc;

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use lesson::chrome::{footer, frame, header, Frame};
use lesson::code::Linker;
use lesson::eli5::{index, li, p, prose, Here};
use site::{comparison, functions, mark, Cell, ANALYSIS, EXPERIMENT, EXTENSION, INTUITION, MATHEMATICS, RUN};

use crate::model::GAPS;
use crate::stream::{core, program, redo, redo_program, stream, Stream, BUDGET, EVERY, METHODS, POINTS, RATES, SEEDS};
use crate::text2 as text;

fn show(x: f64) -> String {
    if x != 0.0 && (x.abs() < 0.00005 || x.abs() >= 1e6) {
        format!("{x:.1e}")
    } else {
        format!("{x:.4}")
    }
}

fn commas(x: f64) -> String {
    lesson::arithmetic::commas(x as usize)
}

const COLORS: [&str; 4] = ["#868e96", "#c92a2a", "#2b8a3e", "#e8590c"];
/// Oja's rule, the QR retraction and the exponential map lie nearly on
/// one another: two of them are dashed so all three show.
const DASHES: [&str; 4] = ["", "", "7 5", "2 4"];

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

const CW: f64 = 640.0;
const CH: f64 = 300.0;

fn chart(s: &Stream, k: usize, g: usize, seed: usize, label: &str) -> Html {
    let top = s.chance.0;
    let x_of = |i: usize| 50.0 + (i * EVERY) as f64 / BUDGET as f64 * (CW - 70.0);
    let y_of = |d: f64| 20.0 + (1.0 - (d / top).clamp(0.0, 1.05)) * (CH - 50.0);
    let lines = (0..4).map(|m| {
        let pts: Vec<String> = s.run(k, g, m, seed).dists.iter().enumerate().map(|(i, d)| format!("{:.1},{:.1}", x_of(i), y_of(*d))).collect();
        html! { <polyline points={pts.join(" ")} fill="none" stroke={COLORS[m]} stroke-width="2" stroke-dasharray={DASHES[m]} /> }
    });
    let ticks = [0.0, 0.25, 0.5, 0.75, 1.0];
    html! {
        <svg viewBox={format!("0 0 {CW} {CH}")} role="img" aria-label={label.to_string()} style="width:100%;height:auto">
            <line x1="50" y1={format!("{:.1}", y_of(top))} x2={format!("{:.1}", CW - 20.0)} y2={format!("{:.1}", y_of(top))} stroke="#ced4da" stroke-dasharray="4 4" />
            <text x={format!("{:.1}", CW - 200.0)} y={format!("{:.1}", y_of(top) - 6.0)} font-size="12" fill="#adb5bd">{ "random planes, on average" }</text>
            { for ticks.iter().map(|t| html! { <text x="6" y={format!("{:.1}", y_of(t * top) + 4.0)} font-size="11">{ format!("{:.2}", t * top) }</text> }) }
            { for [0usize, 10, 20, 30, 40].iter().map(|i| html! { <text x={format!("{:.1}", x_of(*i) - 10.0)} y={format!("{:.1}", CH - 12.0)} font-size="11">{ format!("{}", i * EVERY) }</text> }) }
            { for lines }
        </svg>
    }
}

#[derive(Properties, PartialEq)]
struct ViewProps {
    s: Rc<Stream>,
}

#[function_component(Runs)]
fn runs(props: &ViewProps) -> Html {
    let s = &props.s;
    // (rate, gap, start), and the one before for the sentence of change.
    let choice = use_state(|| (0usize, 1usize, 0usize, None::<(usize, usize, usize)>));
    let (k, g, seed, before) = *choice;
    let pick = |which: usize| {
        let c = choice.clone();
        Callback::from(move |v: usize| {
            let (k, g, seed, _) = *c;
            let next = match which { 0 => (v, g, seed), 1 => (k, v, seed), _ => (k, g, v) };
            c.set((next.0, next.1, next.2, Some((k, g, seed))));
        })
    };
    let rate_names: Vec<String> = RATES.iter().map(|r| format!("rate {r}")).collect();
    let gap_names: Vec<String> = GAPS.iter().map(|n| n.to_string()).collect();
    let seed_names: Vec<String> = (1..=SEEDS).map(|i| format!("start {i}")).collect();
    let here = |k: usize, g: usize, seed: usize| format!("rate {}, the {}, start {}", RATES[k], GAPS[g], seed + 1);
    let change = match before {
        Some((bk, bg, bs)) if (bk, bg, bs) != (k, g, seed) => format!(
            "From {} to {}: {}; {}.",
            here(bk, bg, bs), here(k, g, seed),
            lesson::narrate::moved("the QR retraction's settled distance", s.run(bk, bg, 2, bs).settled, s.run(k, g, 2, seed).settled),
            lesson::narrate::moved("the repaired flat step's", s.run(bk, bg, 0, bs).settled, s.run(k, g, 0, seed).settled)
        ),
        _ => "Choose a rate, a gap and a start; the sentence here then says how the settled distances moved.".to_string(),
    };
    let sum = s.summary(k, g);
    let rows: Vec<(&str, Vec<Cell>)> = METHODS.iter().enumerate().map(|(m, n)| {
        let r = s.run(k, g, m, seed);
        (*n, vec![
            Cell::measured(show(r.settled)),
            Cell::measured(format!("{} ({} to {})", show(sum.mean[m]), show(sum.least[m]), show(sum.most[m]))),
            Cell::measured(show(r.off)),
            Cell::analytical(commas(s.costs[m])),
        ])
    }).collect();
    html! {
        <section class="space" id="runs">
            <h2>{ "Four steps on the same samples" }</h2>
            { p("The distance from each method's plane to the answer, every 25 samples, from the start to the 1000th sample (up: the distance, from 0 to the random planes' average, the dashed line). Oja's rule, the QR retraction and the exponential map lie almost on one another; the last two are dashed so that all three show.") }
            { buttons("the rate", &rate_names, k, pick(0)) }
            { buttons("the gap", &gap_names, g, pick(1)) }
            { buttons("the start", &seed_names, seed, pick(2)) }
            <figure class="flat" style="max-width:none;margin:0">
                { chart(s, k, g, seed, &format!("the distance to the answer by sample for the four methods, {}", here(k, g, seed))) }
                <figcaption>{ format!("{}: the distance to the answer by sample (across: the samples, 0 to 1000).", here(k, g, seed)) }{ mark(true) }</figcaption>
            </figure>
            <p class="note">{ for METHODS.iter().enumerate().map(|(m, n)| html! { <span style={format!("color:{}", COLORS[m])}>{ format!("{n}{}. ", match m { 2 => " (dashed)", 3 => " (dotted)", _ => "" }) }</span> }) }</p>
            <p class="prose" role="status">{ change }</p>
            { comparison(&["settled distance, this start", "settled distance, mean of 5 starts (smallest to largest)", "|Y'Y - I| at the end, this start", "multiplies per sample"], &rows, &[
                format!("This start began {} from the answer; random planes lie {} from it on average.", show(s.run(k, g, 0, seed).dists[0]), show(s.chance.0)),
            ]) }
            <Redo s={s.clone()} k={k} g={g} seed={seed} />
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct RedoProps {
    s: Rc<Stream>,
    k: usize,
    g: usize,
    seed: usize,
}

/// One run redone in the browser, set beside its record.
#[function_component(Redo)]
fn redo_view(props: &RedoProps) -> Html {
    let (k, g, seed) = (props.k, props.g, props.seed);
    let result = use_state(|| None::<(usize, (usize, usize, usize), Result<Vec<f64>, String>)>);
    let busy = use_state(|| false);
    let start = |m: usize| {
        let (result, busy) = (result.clone(), busy.clone());
        Callback::from(move |_| {
            busy.set(true);
            let (result, busy) = (result.clone(), busy.clone());
            Timeout::new(30, move || {
                result.set(Some((m, (k, g, seed), redo(m + 1, g + 1, seed + 1, k + 1))));
                busy.set(false);
            })
            .forget();
        })
    };
    let said = match &*result {
        _ if *busy => "X_eTaL is redoing the run (1000 samples)...".to_string(),
        Some((m, (rk, rg, rs), Ok(v))) => {
            let rec = props.s.run(*rk, *rg, *m, *rs);
            let recorded: Vec<f64> = rec.dists.iter().copied().chain([rec.off]).collect();
            let same = recorded.len() == v.len() && recorded.iter().zip(v).all(|(a, b)| a == b);
            let gap = recorded.iter().zip(v).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
            format!(
                "{}, rate {}, the {}, start {}: redone here, {} numbers, {}; the last distance {}.",
                METHODS[*m], RATES[*rk], GAPS[*rg], rs + 1, v.len(),
                if same { "every one equal to the record to the last digit".to_string() } else { format!("differing from the record by at most {}", show(gap)) },
                show(v[POINTS - 1])
            )
        }
        Some((_, _, Err(e))) => format!("X_eTaL stopped: {e}"),
        None => "Redo this start's run of one method in your browser; the page then sets it beside the record read from data/.".to_string(),
    };
    html! {
        <div class="redo">
            <div class="controls" role="group" aria-label="redo a run">
                { for METHODS.iter().enumerate().map(|(m, n)| html! { <button onclick={start(m)} disabled={*busy}>{ format!("Redo: {n}") }</button> }) }
            </div>
            <p class="prose" role="status">{ said }</p>
        </div>
    }
}

fn analysis(s: &Stream) -> Html {
    let tables = (0..2).map(|k| {
        let rows: Vec<(&str, Vec<Cell>)> = METHODS.iter().enumerate().map(|(m, n)| {
            let sm = |g: usize| s.summary(k, g);
            (*n, (0..3).map(|g| Cell::measured(format!("{} ({} to {})", show(sm(g).mean[m]), show(sm(g).least[m]), show(sm(g).most[m])))).collect())
        }).collect();
        let flat: f64 = (0..3).map(|g| s.summary(k, g).flat_nearer).sum();
        let qr: f64 = (0..3).map(|g| s.summary(k, g).qr_nearer).sum();
        let oja_qr = (0..3).map(|g| s.summary(k, g).oja_vs_qr).fold(0.0, f64::max);
        let qr_exp = (0..3).map(|g| s.summary(k, g).qr_vs_exp).fold(0.0, f64::max);
        let spread = (0..3).map(|g| s.summary(k, g).spread).fold(f64::INFINITY, f64::min);
        let oja_off = (0..3).map(|g| s.summary(k, g).oja_off).fold(0.0, f64::max);
        let sentences = vec![
            format!("On the same samples the repaired flat step settled nearer the answer than the QR retraction on {flat} of the 15 starts and gaps; the QR retraction nearer than Oja's rule on {qr} of 15."),
            format!("Seed by seed, Oja's rule and the QR retraction differed by at most {}, the QR retraction and the exponential map by at most {}; the spread over the five starts of any one method was at least {} on every gap.", show(oja_qr), show(qr_exp), show(spread)),
            format!("Oja's columns drifted from orthonormal by at most {} (|Y'Y - I| at the end).", show(oja_off)),
        ];
        html! { <>
            <h3>{ format!("Rate {}: settled distance, mean of five starts (smallest to largest)", RATES[k]) }</h3>
            { comparison(&["narrow gap", "middle gap", "wide gap"], &rows, &sentences) }
        </> }
    });
    html! { <>
        { for tables }
        { p(&format!("The cost per sample, counted from the code (analytical): the repaired flat step {}, Oja's rule {}, the QR retraction {}, the exponential map {} multiplies. Random planes lie {} from the answer on average and {} at the nearest of 1000.", commas(s.costs[0]), commas(s.costs[1]), commas(s.costs[2]), commas(s.costs[3]), show(s.chance.0), show(s.chance.1))) }
        { for text::ANALYSIS.iter().map(|t| p(t)) }
    </> }
}

#[function_component(Part2)]
pub fn part2() -> Html {
    // The records are read and measured after the page is drawn.
    let got = use_state(|| None::<Result<Rc<Stream>, String>>);
    {
        let got = got.clone();
        let go = got.is_none();
        use_effect_with((), move |_| {
            let timer = go.then(|| Timeout::new(60, move || got.set(Some(stream().map(Rc::new)))));
            move || drop(timer)
        });
    }
    let src = program();
    let redo_tail = redo_program(1, 1, 1, 1)[core().len()..].to_string();
    let linker = Linker::of(&format!("{src}{redo_tail}"));
    let (body, after) = match &*got {
        None => (html! { <section class="panel"><p class="notice" role="status">{ "X_eTaL is reading the 120 runs' records and measuring them..." }</p></section> }, html! {}),
        Some(Err(e)) => (html! { <section class="panel"><p class="notice" role="status">{ format!("X_eTaL stopped: {e}") }</p></section> }, html! {}),
        Some(Ok(s)) => (html! { <>
            <section class="panel"><p class="notice" role="status">{ "The 120 runs' records read and measured." }</p></section>
            <Runs s={s.clone()} />
        </> }, analysis(s)),
    };
    let texts = text::all();
    html! {
        <ContextProvider<Here> context={Here("grassmann-pca".into())}>
        <header>{ header("PCA as descent on the Grassmann manifold, part 2: from samples", text::LEDE) }</header>
        <main>
            { frame(Frame::Question, "The question", html! { <>
                <p class="hint">{ prose(text::HINT) }</p>
                <p class="prose"><b>{ text::QUESTION[0] }</b></p>
                { for text::QUESTION[1..].iter().map(|t| p(t)) }
                <p class="links"><a href="./">{ "Part 1: the exact problem" }</a></p>
            </> }) }
            { frame(Frame::Background, "What you need to know first", html! { <>{ for text::BACKGROUND.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Rationale, "The idea: the same gradient, four things done with it", html! { <>{ for text::RATIONALE.iter().map(|t| p(t)) }</> }) }
            { frame(Frame::Purpose, "What this page is, and is not", html! { <>{ for text::PURPOSE.iter().map(|t| p(t)) }</> }) }
            { frame(INTUITION, "The intuition: a sheet of glass in a gusty wind", html! { <>{ for text::INTUITION.iter().map(|t| p(t)) }</> }) }
            { frame(MATHEMATICS, "The mathematics: one sample, four steps", html! { <>{ for text::MATHEMATICS.iter().map(|t| p(t)) }</> }) }
            { frame(EXPERIMENT, "The experiment: the same samples for every method", html! { <>{ for text::EXPERIMENT.iter().map(|t| p(t)) }</> }) }
            { frame(RUN, "The run: 120 runs of 1000 samples, offline, read back here", html! { <>
                { for text::RUN.iter().map(|t| p(t)) }
                <pre class="note">{ crate::stream::RUNS }</pre>
            </> }) }
            { body }
            { frame(ANALYSIS, "The analysis: where each method settled", after) }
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
                { p("And to redo one run (here the repaired flat step, narrow gap, start 1, rate 0.01; the buttons choose the numbers):") }
                { linker.block(&redo_tail) }
                <p class="links"><a href="../doc/demos-grassmann-pca-grassmann-stream.xtl.html">{ "This program in the cross-reference" }</a></p>
            </section>
        </main>
        { footer() }
        </ContextProvider<Here>>
    }
}
