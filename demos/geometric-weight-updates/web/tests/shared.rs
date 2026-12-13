//! Part 2's model natively: the page runs the command line's core with
//! the same records, the records were made by this model, what it reads
//! back is what the command line prints, a set drawn has the points the
//! program computed; and the new-eyes checks.

use geometric_weight_updates_web::shared::{block, core, picture, COLUMNS, DRAWN, RUNS, SETS, SOURCE};

fn golden() -> &'static str {
    include_str!("../../reg/cli-shared-subspace.out")
}

fn golden_rows() -> Vec<Vec<f64>> {
    golden().lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

/// The git blob id of the program up to a marker, as data/shared-runs.txt names it.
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
    assert_eq!(golden().lines().filter(|l| l.starts_with("ok: ")).count(), 5);
}

#[test]
fn the_records_were_made_by_this_model() {
    assert_eq!(blob_upto("# -- end of the model"), recorded("model = "));
}

#[test]
fn what_the_page_reads_is_what_the_command_line_prints() {
    let b = block().unwrap();
    let rows = golden_rows();
    assert_eq!(b.settings, [8.0, 2.0, 32.0, 0.1, 0.1, 400.0, 30.0, 10.0]);
    assert!(rows.iter().any(|r| r == &b.settings));
    for t in &b.tasks {
        let row = vec![t.train, t.held, t.fit_most, t.true_sharing, t.true_nothing, t.relative_most];
        assert!(rows.iter().any(|r| r == &row), "{row:?}");
    }
    assert_eq!(b.sets.len(), 5 * SETS.len());
    for m in &b.sets {
        assert!(rows.iter().any(|r| r == &m.numbers()), "{:?}", m.numbers());
        // Shares are shares, largest first.
        assert!((m.shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
        assert!(m.shares.windows(2).all(|w| w[0] >= w[1]));
    }
    assert!(rows.iter().any(|r| r == &vec![b.chance.0, b.chance.1]));
    for o in &b.over {
        assert!(rows.iter().any(|r| r == &vec![o.top2.0, o.top2.1, o.distance.0, o.distance.1, o.directions.0, o.directions.1]));
    }
    // The worked example is repetition 1's first set.
    assert_eq!(b.worked.shares, b.set(0, 0).shares);
    assert_eq!(b.worked.angles, b.set(0, 0).angles);
}

#[test]
fn what_the_analysis_says_is_what_was_measured() {
    let b = block().unwrap();
    for s in 0..5 {
        // The ten that share: nearly all the variance in two directions, within 0.05 of the shared plane.
        assert!(b.set(s, 1).top2 > 0.99 && b.set(s, 1).distance < 0.05);
        // The controls: their top two explain less than the mixed set's and lie farther than 1.4 from the shared plane.
        for c in [2, 3] {
            assert!(b.set(s, c).top2 < b.set(s, 0).top2 && b.set(s, c).distance > 1.4 && b.set(s, c).directions >= 6.0);
        }
        // B alone lies nearer the shared plane than the updates, in every repetition.
        assert!(b.set(s, 5).distance < b.set(s, 0).distance);
        // The mixed set and its true updates agree to a few hundredths.
        assert!((b.set(s, 0).distance - b.set(s, 4).distance).abs() < 0.05);
    }
    // After a change of gauge, B's distance moves nearer in some repetitions and farther in others.
    let nearer = (0..5).filter(|s| b.set(*s, 6).distance < b.set(*s, 5).distance).count();
    assert!(nearer > 0 && nearer < 5);
}

#[test]
fn a_set_drawn_is_what_the_command_line_prints() {
    let pic = picture(0, 0).unwrap();
    assert_eq!(pic.columns.len(), DRAWN * COLUMNS);
    let last = golden().lines().last().unwrap();
    let v: Vec<f64> = last.split_whitespace().map(|t| t.parse().unwrap()).collect();
    assert_eq!(v.len(), DRAWN * 3 * COLUMNS + 6);
    assert_eq!(pic.columns[1], [v[1], v[COLUMNS + 1], v[2 * COLUMNS + 1]]);
    assert_eq!(pic.shared[1], [v[DRAWN * 3 * COLUMNS + 1], v[DRAWN * 3 * COLUMNS + 3], v[DRAWN * 3 * COLUMNS + 5]]);
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&geometric_weight_updates_web::text2::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in geometric_weight_updates_web::text2::all() {
        assert_eq!(lesson::narrate::forbidden(t), Vec::<&str>::new(), "{t:.60}");
    }
}

#[test]
fn every_library_function_the_program_calls_is_found_in_its_source() {
    for (lib, name) in lesson::explain::calls(SOURCE) {
        assert!(lesson::explain::definition(&lib, &name).is_some(), "{lib}:{name}");
    }
}

/// SHA-1, for the blob ids the records name (FIPS 180-4).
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
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
