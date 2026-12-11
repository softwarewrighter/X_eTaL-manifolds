//! Part 2's model natively: the page runs the command line's core with
//! the same records, the records were made by this model and these
//! measures, what it reads back is what the command line prints, a
//! layer drawn has the points and graph the program built, one
//! network's graphs measured again equal its record; and the new-eyes
//! checks.

use topology_and_dimension_web::graphs::{again, block, core, picture, RUNS, SOURCE, KS, POINTS};

fn golden() -> &'static str {
    include_str!("../../reg/cli-topology-graphs.out")
}

fn golden_rows() -> Vec<Vec<f64>> {
    golden().lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

/// The git blob id of the program up to a marker, as data/graphs-runs.txt names it.
fn blob_upto(marker: &str) -> String {
    let part = &SOURCE[..SOURCE.find(marker).unwrap() + marker.len() + 1];
    sha1(format!("blob {}\0{}", part.len(), part).as_bytes())
}

fn recorded(key: &str) -> String {
    RUNS.lines().find_map(|l| l.strip_prefix(key)).unwrap().split_whitespace().next().unwrap().to_string()
}

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est"));
    assert_eq!(golden().lines().filter(|l| l.starts_with("FAIL")).count(), 0);
    assert!(golden().lines().filter(|l| l.starts_with("ok: ")).count() >= 9);
}

#[test]
fn the_records_were_made_by_this_model_and_these_measures() {
    assert_eq!(blob_upto("# -- end of the model"), recorded("model = "));
    assert_eq!(blob_upto("# -- end of the measures"), recorded("measures = "));
}

#[test]
fn what_the_page_reads_is_what_the_command_line_prints() {
    let rows = golden_rows();
    for d in 0..2 {
        let b = block(d).unwrap();
        assert_eq!(b.graphs.len(), 45);
        assert_eq!(b.settings[5..8], [5.0, 10.0, 20.0]);
        for n in &b.nets {
            assert!(rows.iter().any(|g| g == &vec![n.train, n.held, n.own, n.loss]), "{n:?}");
        }
        for s in &b.summaries {
            let row: Vec<f64> = s
                .conditions
                .iter()
                .flat_map(|c| [c.mean, c.least, c.most, c.negative, c.pieces_last, c.pieces_first, c.cut_last, c.kept])
                .chain([s.below_untrained, s.below_shuffled])
                .collect();
            assert!(rows.iter().any(|g| g == &row), "{row:?}");
        }
        // Every coefficient a correlation, every share a share.
        assert!(b.graphs.iter().all(|g| (-1.0..=1.0).contains(&g.coefficient) && (0.0..=1.0).contains(&g.negative) && g.kept <= POINTS as f64));
        assert!(b.graphs.iter().all(|g| g.layers.iter().all(|r| r[0] >= 1.0 && r[1] >= 1.0 && (0.0..=1.0).contains(&r[2]))));
    }
}

#[test]
fn a_layer_drawn_is_the_programs_graph() {
    let pic = picture(0, 0, 0, 0, 6).unwrap();
    assert_eq!(pic.points.len(), POINTS);
    assert_eq!(pic.classes.len(), POINTS);
    assert!(pic.classes.iter().all(|c| *c <= 1));
    // Every point has at least k edges, and the worked curvature is u:f_orman's.
    let mut degree = vec![0; POINTS];
    for (i, j) in &pic.edges {
        degree[*i] += 1;
        degree[*j] += 1;
    }
    assert!(degree.iter().all(|d| *d >= KS[0]));
    assert_eq!(pic.worked[4], pic.worked[5]);
    assert_eq!(pic.worked[1], degree[0] as f64);
}

#[test]
fn one_networks_graphs_again_equal_its_record() {
    let b = block(1).unwrap();
    let (g, gap) = again(1, 2, 3, 0).unwrap();
    assert_eq!(gap, 0.0);
    assert_eq!(&g, b.graphs(2, 0, 3));
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&topology_and_dimension_web::text2::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in topology_and_dimension_web::text2::all() {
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
