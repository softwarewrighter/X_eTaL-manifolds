//! The model natively: the page runs the command line's core with the
//! same records, what it reads back is what the command line prints,
//! the records were made by this model, a run's first epochs again equal
//! its record; and the new-eyes checks.

use topology_and_dimension_web::model::{again, block, core, settings, stages, states, RUNS, SOURCE, STEPS};

fn golden() -> &'static str {
    include_str!("../../reg/cli-topology-and-dimension.out")
}

fn golden_rows() -> Vec<Vec<f64>> {
    golden().lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est"));
    assert_eq!(golden().lines().filter(|l| l.starts_with("FAIL")).count(), 0);
}

#[test]
fn the_records_were_made_by_this_model() {
    // data/runs.txt names the git blob of the program up to the end of its model.
    let model = &SOURCE[..SOURCE.find("# -- end of the model").unwrap() + "# -- end of the model\n".len()];
    let blob = format!("blob {}\0{}", model.len(), model);
    let want = RUNS.lines().find_map(|l| l.strip_prefix("model = ")).unwrap().split_whitespace().next().unwrap();
    assert_eq!(sha1(blob.as_bytes()), want);
}

#[test]
fn the_settings_are_the_programs() {
    let s = settings().unwrap();
    assert_eq!(s.steps as usize, STEPS);
    assert_eq!(s.sizes, vec![4.0, 42.0, 45.0, 41.0]);
    assert!(golden_rows().iter().any(|r| r == &s.sizes));
}

#[test]
fn what_the_page_reads_is_what_the_command_line_prints() {
    let rows = golden_rows();
    for r in 0..2 {
        let b = block(r).unwrap();
        for m in &b.runs {
            let row = vec![m.loss, m.train, m.held, m.whole, m.wrong, m.det, m.folded, m.bound];
            assert!(rows.iter().any(|g| g == &row), "{row:?}");
        }
        for s in &b.summaries {
            let row: Vec<f64> = s.held.iter().chain(&s.whole).chain(&s.wrong).copied().chain([s.det, s.folded, s.bound, s.loss, s.clean]).collect();
            assert!(rows.iter().any(|g| g == &row), "{row:?}");
        }
    }
}

#[test]
fn the_rings_drawn_map_by_map() {
    for k in 0..4 {
        let st = states(0, k, 1).unwrap();
        assert_eq!(st.blocks.len(), stages(k));
        assert!(st.blocks.iter().all(|b| b.len() == 200));
        // The input has no fourth coordinate.
        assert!(st.blocks[0].iter().all(|p| p[3] == 0.0));
    }
}

#[test]
fn a_runs_first_epochs_again_equal_its_record() {
    let (losses, gap) = again(0, 1, 0, 3).unwrap();
    assert_eq!(losses.len(), 4);
    assert_eq!(gap, 0.0);
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&topology_and_dimension_web::text::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in topology_and_dimension_web::text::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(SOURCE) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}

/// SHA-1 (FIPS 180-4), for the git blob id of the model.
fn sha1(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut m = data.to_vec();
    let bits = (data.len() as u64) * 8;
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&bits.to_be_bytes());
    for chunk in m.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
