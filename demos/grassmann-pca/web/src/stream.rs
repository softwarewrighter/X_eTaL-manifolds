//! The model of part 2: the demo's second X_eTaL program
//! (grassmann-stream.xtl), its core followed by one `r_avel` line per
//! array the page shows, with the offline runs' records (data/, written
//! by train/train.sh from the same program) put where the program's
//! `[]N_GET` reads them. One run can be redone in the browser and set
//! beside its record. Nothing here computes a number.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../grassmann-stream.xtl");
pub const RUNS: &str = include_str!("../../data/runs.txt");

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 6] = [
    ("data/stream-r1-g1.txt", include_str!("../../data/stream-r1-g1.txt")),
    ("data/stream-r1-g2.txt", include_str!("../../data/stream-r1-g2.txt")),
    ("data/stream-r1-g3.txt", include_str!("../../data/stream-r1-g3.txt")),
    ("data/stream-r2-g1.txt", include_str!("../../data/stream-r2-g1.txt")),
    ("data/stream-r2-g2.txt", include_str!("../../data/stream-r2-g2.txt")),
    ("data/stream-r2-g3.txt", include_str!("../../data/stream-r2-g3.txt")),
];

/// The four methods of part 2, in the program's order.
pub const METHODS: [&str; 4] = ["flat step, repaired", "Oja's rule", "Riemannian step, QR retraction", "Riemannian step, exponential map"];
/// The two rates, and the three gaps (as part 1's).
pub const RATES: [f64; 2] = [0.01, 0.05];
pub const GAP_VALUES: [f64; 3] = [2.7, 2.0, 1.0];
pub const SEEDS: usize = 5;
/// Samples per run, and how often the distance is recorded.
pub const BUDGET: usize = 1000;
pub const EVERY: usize = 25;
pub const POINTS: usize = BUDGET / EVERY + 1;

pub fn core() -> &'static str {
    section(SOURCE, "\"mf:\" u_se< \"Manifold\"", "# -- end of the core")
}

/// What the page reads back, one array per line.
pub const READ: [(&str, usize); 6] = [("records", 120 * 42), ("settled", 120), ("summaries", 6 * 20), ("u:c_hance 0", 2), ("costs", 4), ("overGaps", 2 * 8)];

pub fn program() -> String {
    let mut s = format!("{}# -- what the page reads back, one array per line\n", core());
    for (name, _) in READ {
        s += &format!("r_avel {name}\n");
    }
    s
}

/// The program that redoes one run (method m, gap g, seed, rate k; all from 1).
pub fn redo_program(m: usize, g: usize, seed: usize, k: usize) -> String {
    format!("{}# -- one run redone in the browser\nr_avel u:r_un ({m}, {:?}, {seed}, {:?})\n", core(), GAP_VALUES[g - 1], RATES[k - 1])
}

fn files() -> Vec<(String, String)> {
    RECORDS.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
}

/// One run: the distance at the start and every 25 samples, then |Y'Y - I|.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub dists: Vec<f64>,
    pub off: f64,
    pub settled: f64,
}

/// A rate and gap's summary (the program's u:s_ummary).
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub mean: Vec<f64>,
    pub least: Vec<f64>,
    pub most: Vec<f64>,
    pub oja_off: f64,
    pub oja_vs_qr: f64,
    pub qr_vs_exp: f64,
    pub flat_vs_qr: f64,
    pub spread: f64,
    pub flat_nearer: f64,
    pub qr_nearer: f64,
    pub least_spread: f64,
}

/// A rate's three gaps together (the program's u:o_verGaps).
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    pub flat_nearer: f64,
    pub qr_nearer: f64,
    pub oja_vs_qr: f64,
    pub qr_vs_exp: f64,
    pub least_spread: f64,
    pub oja_off: f64,
    pub flat_vs_qr: f64,
    /// The gaps (of 3) on which Oja's rule and the QR retraction differed by less than the gap's smallest spread.
    pub within: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stream {
    /// 120 runs: rate, gap, method, seed.
    pub runs: Vec<Run>,
    /// Rate by rate, gap by gap.
    pub summaries: Vec<Summary>,
    pub chance: (f64, f64),
    pub costs: Vec<f64>,
    /// Rate by rate, the gaps together.
    pub over: Vec<Over>,
}

/// The index of a run (all from 0).
pub fn index(k: usize, g: usize, m: usize, seed: usize) -> usize {
    k * 60 + g * 20 + m * 5 + seed
}

impl Stream {
    pub fn run(&self, k: usize, g: usize, m: usize, seed: usize) -> &Run {
        &self.runs[index(k, g, m, seed)]
    }
    pub fn summary(&self, k: usize, g: usize) -> &Summary {
        &self.summaries[k * 3 + g]
    }
}

pub fn stream() -> Result<Stream, String> {
    let (out, _) = output_with(&files(), &program(), READ.len())?;
    let mut got = Vec::new();
    for (i, (name, n)) in READ.iter().enumerate() {
        got.push(numbers::<f64>(&out[i], *n).map_err(|e| format!("{name}: {e}"))?);
    }
    let runs = got[0].chunks(42).zip(&got[1]).map(|(r, s)| Run { dists: r[..41].to_vec(), off: r[41], settled: *s }).collect();
    let summaries = got[2]
        .chunks(20)
        .map(|v| Summary {
            mean: v[0..4].to_vec(),
            least: v[4..8].to_vec(),
            most: v[8..12].to_vec(),
            oja_off: v[12],
            oja_vs_qr: v[13],
            qr_vs_exp: v[14],
            flat_vs_qr: v[15],
            spread: v[16],
            flat_nearer: v[17],
            qr_nearer: v[18],
            least_spread: v[19],
        })
        .collect();
    let over = got[5]
        .chunks(8)
        .map(|v| Over { flat_nearer: v[0], qr_nearer: v[1], oja_vs_qr: v[2], qr_vs_exp: v[3], least_spread: v[4], oja_off: v[5], flat_vs_qr: v[6], within: v[7] })
        .collect();
    Ok(Stream { runs, summaries, chance: (got[3][0], got[3][1]), costs: got[4].clone(), over })
}

/// One run redone: its 41 distances and |Y'Y - I|.
pub fn redo(m: usize, g: usize, seed: usize, k: usize) -> Result<Vec<f64>, String> {
    let (out, _) = output_with(&files(), &redo_program(m, g, seed, k), 1)?;
    numbers::<f64>(&out[0], 42)
}
