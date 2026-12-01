//! Part 2's model natively: the page runs the command line's core, reads
//! what it prints, the records replay, and the comparisons hold.

use dynamics_explorer_web::flows::{core, program, run, KINDS, SOURCE};

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()));
    assert!(!core().contains("ch:t_est"));
    assert!(core().contains("# -- end of the model"));
    assert!(program().starts_with(core()));
}

#[test]
fn part_two_reads_what_the_command_line_prints_and_replays_its_records() {
    let golden = include_str!("../../reg/cli-dynamics-flows.out");
    let f = run().unwrap();
    let parsed: Vec<Vec<f64>> = golden.lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect();
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1e-300);
    let printed = |v: &[f64]| parsed.iter().any(|l| l.len() == v.len() && l.iter().zip(v).all(|(a, b)| near(*a, *b)));
    for w in &f.ways {
        assert!(printed(&[w.train_loss, w.train_accuracy, w.held_loss, w.held_accuracy]), "a way's row");
        let off: Vec<f64> = w.off_largest.iter().chain(&w.off_mean).copied().collect();
        assert!(printed(&off), "a way's distance from the sphere");
    }
    assert!(printed(&f.circle_row), "the circle's row");
    assert!(printed(&f.gradient_gaps), "the gradient's gaps");
    assert_eq!(golden.lines().filter(|l| l.starts_with("FAIL")).count(), 0);
    assert_eq!(golden.lines().filter(|l| l.starts_with("ok: ")).count(), 11);
    // The page's run of each training's first epochs equals the records it reads.
    assert!(f.page_gap < 1e-12);
}

#[test]
fn the_comparisons_hold_on_the_numbers() {
    let f = run().unwrap();
    let pr = &f.preset;
    assert_eq!((f.ways.len(), KINDS.len()), (3, 3));
    assert_eq!(f.train.len() + f.held.len(), f.y.len());
    for w in &f.ways {
        assert_eq!(w.loss.len(), pr.epochs + 1);
        assert_eq!((w.states.len(), w.lon_lat.len(), w.off_largest.len()), (pr.steps + 1, pr.steps + 1, pr.steps + 1));
        assert!(w.states.iter().all(|s| s.len() == f.y.len()));
        assert_eq!(w.map.len(), f.map_points.len());
        // Every way starts from the same points on the sphere.
        assert_eq!(w.states[0], f.ways[0].states[0]);
    }
    // Held to the sphere: on it at every step within the tolerance; the flat way leaves it.
    assert!(f.ways[2].off_largest.iter().all(|x| *x < pr.tol));
    assert!(f.ways[0].off_largest.iter().copied().fold(0.0, f64::max) > 0.01);
    assert!(f.ways[2].cost > f.ways[0].cost && f.ways[1].cost > f.ways[0].cost);
    assert!(f.gradient_gaps.iter().all(|g| *g < 1e-8));
    // The circle: the order kept at every step held to the circle; the written field separates; on the circle it has nothing left.
    assert_eq!(f.order_kept.len(), pr.circle_steps + 1);
    assert!(f.order_kept.iter().all(|k| *k));
    assert!(f.circle.iter().flatten().all(|p| p[2] == 0.0));
    assert_eq!(f.written_separates, 1.0);
    assert!(f.circle_field < 1e-12);
    assert_eq!((f.circle.len(), f.lift.len(), f.written.len()), (pr.circle_steps + 1, pr.circle_steps + 1, pr.circle_steps + 1));
}
