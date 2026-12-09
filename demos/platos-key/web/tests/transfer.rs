//! Part 2's model natively: the page runs the command line's core, reads
//! what it prints for seed 1, the record replays, the document's run is
//! seed 1's; and the new-eyes checks of part 2's words.

use platos_key_web::transfer::{core, pooled, program, run, SOURCE};

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()));
    assert!(!core().contains("ch:t_est"));
    assert!(core().contains("# -- end of the model"));
    assert!(program(1).starts_with(core()) && program(3).ends_with("r_avel u:w_orked 3\n"));
}

#[test]
fn seed_one_reads_what_the_command_line_prints() {
    let golden = include_str!("../../reg/cli-platos-transfer.out");
    let s = run(1).unwrap();
    let parsed: Vec<Vec<f64>> = golden.lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect();
    let printed = |v: &[f64]| parsed.iter().any(|l| l == v);
    for t in &s.trials {
        assert!(printed(&[if t.kept { 1.0 } else { 0.0 }, t.count as f64, t.scale, t.orth, t.resid_fit, t.resid_held]), "a trial's head");
        let totals: Vec<f64> = (0..9).map(|r| t.total(r)).collect();
        assert!(printed(&totals), "a trial's hits per map: {totals:?}");
        assert!(printed(&t.sweep), "a trial's sweep");
    }
    assert!(printed(&s.knn) && printed(&s.knn_shuffled), "mutual neighbors");
    let ang: Vec<f64> = s.cosines.iter().copied().chain([s.distance]).collect();
    assert!(printed(&ang), "the principal angles");
    assert!(printed(&[s.gradient_gap]), "the gradient check");
    assert!(printed(&s.to_answers), "the distances to the answers' span");
    let w = &s.worked;
    assert!(printed(&w.z) && printed(&w.mu_a) && printed(&w.centered) && printed(&w.turned) && printed(&w.mu_b) && printed(&w.mapped) && printed(&w.logits), "the worked fact");
    assert!(printed(&[w.picked as f64, w.damaged as f64, w.truth as f64]), "the worked fact's answers");
    // The worked fact is the first that counts, and it comes back.
    assert_eq!((w.fact, w.picked, w.truth), (19, 10, 10));
    assert_eq!(golden.lines().filter(|l| l.starts_with("FAIL")).count(), 0);
    // The record replays, the step's gradient is the loss's, and seed 1
    // is the document's run: five facts count, Plato's Key gives back five.
    assert!(s.page_gap < 1e-12 && s.gradient_gap < 1e-7);
    assert_eq!((s.trials[0].count, s.trials[0].total(0)), (5, 5.0));
    assert_eq!(s.trials[0].probe, vec![19, 20, 21, 22, 23, 24]);
    assert_eq!(s.accuracy, [1.0, 1.0]);
    assert_eq!(s.ranks, [10, 12]);
    // The reference gives back every fact that counts.
    assert!(s.trials.iter().all(|t| t.total(5) == t.count as f64 && t.kept));
    let (hits, count) = pooled(std::slice::from_ref(&s), 0);
    assert_eq!((hits[0], count), (5.0, 5));
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    let texts = platos_key_web::text2::all();
    assert_eq!(lesson::eli5::missing(&texts), Vec::<String>::new());
}

/// The shell renders a word that opens its explanation only outside bold
/// text: a mark inside `**...**` shows raw.
pub fn marks_in_bold(t: &str) -> Vec<String> {
    t.split("**").skip(1).step_by(2).filter(|b| b.contains('[')).map(|b| b.to_string()).collect()
}

#[test]
fn no_word_that_opens_sits_in_bold() {
    for t in platos_key_web::text::all().into_iter().chain(platos_key_web::text2::all()) {
        assert_eq!(marks_in_bold(t), Vec::<String>::new(), "{t:.60}");
    }
    assert_eq!(marks_in_bold("**Fitted and [held out|held-out].** x"), vec!["Fitted and [held out|held-out]."]);
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in platos_key_web::text2::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(&program(1)) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}
