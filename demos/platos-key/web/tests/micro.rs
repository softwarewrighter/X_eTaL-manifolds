//! The page's model natively: the page runs the command line's core,
//! what it reads back is what the command line prints, the numbers are
//! the constructions'; and the new-eyes checks.

use platos_key_web::micro::{core, program, run, SOURCE};

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est") && program().starts_with(core()));
}

#[test]
fn the_page_reads_what_the_command_line_prints() {
    let golden = include_str!("../../reg/cli-platos-key.out");
    let a = run().unwrap();
    assert!(golden.contains(&format!("{:?}", a.norm)));
    // Each printed line read as numbers; the page's arrays must be among them.
    let rows: Vec<Vec<f64>> = golden.lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect();
    for c in &a.cases {
        assert!(rows.iter().any(|r| r == &c.errors), "{:?}", c.errors);
    }
    assert!(rows.iter().any(|r| r == &a.sweep), "{:?}", a.sweep);
    assert_eq!(golden.lines().filter(|l| l.starts_with("FAIL")).count(), 0);
}

#[test]
fn the_numbers_are_the_constructions() {
    let a = run().unwrap();
    assert!((a.norm - 505f64.sqrt()).abs() < 1e-12 && (a.squares - 505.0).abs() < 1e-9);
    // The turn: both fits exact; the mirror: the SVD exact, the closed form not.
    assert!(a.flat_fits[0].1 < 1e-9 && a.flat_fits[1].1 < 1e-9 && a.flat_fits[3].1 < 1e-9 && a.flat_fits[2].1 > 0.5);
    let e = |c: usize, m: usize| a.cases[c].errors[m];
    assert!(e(0, 0) < 1e-9 && e(2, 0) < 1e-9 && e(4, 0) < 1e-9);
    assert!(e(3, 2) < e(3, 0), "ridge follows the stretch, the rotation cannot");
    assert!((0..5).all(|c| e(c, 3) > 0.5), "no alignment is far off");
    assert_eq!(a.rank_cut, 2);
    assert!((a.cases[4].defect - 1.0).abs() < 1e-9, "the cut map drops one direction");
    // Uncut: the same on the held-out facts, orthogonal, the scale apart off the plane.
    assert!(a.uncut[0] < 1e-9 && a.uncut[1] < 1e-9 && a.uncut[2] < 1e-9 && (a.uncut[3] - 2.5).abs() < 1e-9);
    // The scales: both 2.5 exactly; with noise, the least-squares one the smaller.
    assert!((a.scales[0].0 - 2.5).abs() < 1e-9 && (a.scales[0].1 - 2.5).abs() < 1e-9 && a.scales[1].1 < a.scales[1].0);
    assert!(a.chain[0] < 1e-9 && a.sweep[5] < a.sweep[0]);
    assert_eq!((a.cases[0].recipient.len(), a.cases[0].mapped.len(), a.cases[0].mapped[0].len()), (24, 4, 6));
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    let texts = platos_key_web::text::all();
    assert_eq!(lesson::eli5::missing(&texts), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in platos_key_web::text::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(&program()) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}
