//! Part 2's model natively: the page runs the command line's core with
//! the same records, what it reads back is what the command line
//! prints, a run redone equals its record; and the new-eyes checks.

use grassmann_pca_web::stream::{core, index, program, redo, stream, RUNS, SOURCE};

fn golden_rows() -> Vec<Vec<f64>> {
    include_str!("../../reg/cli-grassmann-stream.out").lines().map(|l| l.split_whitespace().filter_map(|t| t.parse().ok()).collect()).collect()
}

#[test]
fn the_page_runs_the_command_lines_core() {
    assert!(SOURCE.contains(core()) && !core().contains("ch:t_est") && program().starts_with(core()));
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
fn what_the_page_reads_is_what_the_command_line_prints() {
    let s = stream().unwrap();
    let rows = golden_rows();
    let settled: Vec<f64> = s.runs.iter().map(|r| r.settled).collect();
    assert!(rows.iter().any(|r| r == &settled));
    assert!(rows.iter().any(|r| r == &vec![s.chance.0, s.chance.1]));
    assert!(rows.iter().any(|r| r == &s.costs));
    assert_eq!(s.costs, vec![96.0, 84.0, 144.0, 478.0]);
    assert_eq!(include_str!("../../reg/cli-grassmann-stream.out").lines().filter(|l| l.starts_with("FAIL")).count(), 0);
    // Every settled distance below the chance level; Oja's columns off orthonormal, the others not.
    assert!(s.runs.iter().all(|r| r.settled < s.chance.0));
    assert!(s.summaries.iter().all(|m| m.oja_off > 1e-3 && m.spread > 0.0));
}

#[test]
fn a_run_redone_equals_its_record() {
    let s = stream().unwrap();
    let v = redo(3, 3, 2, 1).unwrap();
    let r = &s.runs[index(0, 2, 2, 1)];
    assert_eq!(v[..41], r.dists[..]);
    assert_eq!(v[41], r.off);
}

#[test]
fn every_word_that_opens_names_an_idea_the_glossary_has() {
    assert_eq!(lesson::eli5::missing(&grassmann_pca_web::text2::all()), Vec::<String>::new());
}

#[test]
fn no_verdict_word_in_the_prose() {
    for t in grassmann_pca_web::text2::all() {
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
