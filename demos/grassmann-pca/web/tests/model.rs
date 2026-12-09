//! The page's model natively: the page runs the command line's core,
//! what it reads back is what the command line prints, the numbers are
//! the construction's; and the new-eyes checks.

use grassmann_pca_web::model::{core, first, first_program, gap, gap_program, rate, rate_program, SOURCE};

fn golden_rows() -> Vec<Vec<f64>> {
    include_str!("../../reg/cli-grassmann-pca.out").lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est"));
    assert!(first_program().starts_with(core()) && gap_program(2).starts_with(core()) && rate_program(3).starts_with(core()));
}

#[test]
fn the_first_part_is_what_the_command_line_prints() {
    let f = first().unwrap();
    let rows = golden_rows();
    assert!(rows.iter().any(|r| r == &vec![f.chance.0, f.chance.1]));
    assert!(rows.iter().any(|r| r == &f.plane_miss), "{:?}", f.plane_miss);
    // The worked step: the distance falls, the step's angles are short, cos^2 + sin^2 = 1.
    let w = &f.worked;
    assert!(w.after < w.before && w.s.iter().all(|s| *s > 0.0 && *s < 0.5));
    assert!(w.cos.iter().zip(&w.sin).all(|(c, s)| (c * c + s * s - 1.0).abs() < 1e-12));
    // The plane in three dimensions comes nearer the answer at every step.
    assert!(f.plane_miss.windows(2).all(|d| d[1] < d[0]) && f.planes.len() == 16 && f.corners.len() == 16);
    assert_eq!(f.spectra.len(), 3);
    assert_eq!(include_str!("../../reg/cli-grassmann-pca.out").lines().filter(|l| l.starts_with("FAIL")).count(), 0);
}

#[test]
fn a_gap_is_what_the_command_line_prints() {
    let g = gap(3).unwrap();
    let rows = golden_rows();
    let summary: Vec<f64> = g.fewest.iter().chain(&g.most).chain(&g.worst_off).chain(&g.lost_seeds).copied().chain([g.retract_vs_exp]).collect();
    assert!(rows.iter().any(|r| r == &summary), "{summary:?}");
    // Held to the manifold: orthonormal at the end; conjugate gradient within the budget on every start.
    assert!(g.worst_off[1..].iter().all(|o| *o < 1e-12));
    assert!((0..5).all(|s| g.run(4, s).reached <= 200));
    assert!(g.retract_vs_exp <= 1.0);
    assert!(g.run(0, 0).lost <= 200, "the unrepaired flat step loses its plane");
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&grassmann_pca_web::text::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in grassmann_pca_web::text::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(SOURCE) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}

#[test]
fn the_costs_work_and_rates_are_what_the_command_line_prints() {
    let rows = golden_rows();
    let f = first().unwrap();
    assert_eq!(f.costs, vec![96.0, 156.0, 204.0, 538.0, 4148.0]);
    let middle = gap(2).unwrap();
    assert!(rows.iter().any(|r| r == &middle.work), "{:?}", middle.work);
    // The work is the measured steps times the counted cost.
    assert_eq!(middle.work[2], middle.fewest[2] * f.costs[2]);
    let r = rate(3).unwrap();
    assert!(rows.iter().any(|row| row == &r.summary), "{:?}", r.summary);
    assert_eq!(r.reached.len(), 10);
}
