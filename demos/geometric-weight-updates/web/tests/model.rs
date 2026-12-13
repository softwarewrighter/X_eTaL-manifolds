//! The page's model natively: the page runs the command line's core,
//! what it reads back is what the command line prints, the numbers are
//! the construction's; and the new-eyes checks.

use geometric_weight_updates_web::model::{core, first, first_program, way, way_program, SOURCE};

fn golden_rows() -> Vec<Vec<f64>> {
    include_str!("../../reg/cli-geometric-weight-updates.out").lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est"));
    assert!(first_program().starts_with(core()) && way_program(4).starts_with(core()));
}

#[test]
fn the_first_part_is_what_the_command_line_prints() {
    let f = first().unwrap();
    let rows = golden_rows();
    assert!(rows.iter().any(|r| r == &vec![f.loss_fit]));
    assert!(rows.iter().any(|r| r == &vec![f.chance.0, f.chance.1]));
    assert!(rows.iter().any(|r| r == &f.counts[0]) && rows.iter().any(|r| r == &f.counts[1]));
    let g = &f.gauged;
    assert!(rows.iter().any(|r| r == &vec![g.gap, g.balance.0, g.balance.1, g.norm_b.0, g.norm_b.1]));
    // The worked step lowers the loss and turns the plane by short angles.
    let w = &f.worked;
    assert!(w.loss.1 < w.loss.0 && w.s.iter().all(|s| *s > 0.0 && *s < 0.5));
    // The picture: 16 frames; the unit arrow keeps length 1 and ends nearer the line than the free one.
    assert_eq!(f.frames.len(), 16);
    assert!(f.frames.iter().all(|x| (x.u.iter().map(|c| c * c).sum::<f64>() - 1.0).abs() < 1e-12));
    assert!(f.frames[15].angle_u < f.frames[15].angle_b && f.frames[15].len_b > 1.0);
    assert_eq!(include_str!("../../reg/cli-geometric-weight-updates.out").lines().filter(|l| l.starts_with("FAIL")).count(), 0);
}

#[test]
fn a_way_is_what_the_command_line_prints() {
    let rows = golden_rows();
    for k in [4, 6] {
        let w = way(k).unwrap();
        assert!(rows.iter().any(|r| r == &w.summary.numbers()), "way {k}: {:?}", w.summary.numbers());
        assert_eq!(w.runs.len(), 5);
        // On the manifold: orthonormal columns at the end.
        assert!(w.runs.iter().all(|r| r.off < 1e-12));
    }
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&geometric_weight_updates_web::text::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in geometric_weight_updates_web::text::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(SOURCE) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}
