//! The model of part 2: the demo's second X_eTaL program
//! (shared-subspace.xtl), its core followed by one `r_avel` line per
//! array the page shows, with the offline runs' records (data/, written
//! by train/train.sh from the same program) put where the program's
//! `[]N_GET` reads them. Nothing here computes a number.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../shared-subspace.xtl");
pub const RUNS: &str = include_str!("../../data/shared-runs.txt");

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 5] = [
    ("data/tasks-s1.txt", include_str!("../../data/tasks-s1.txt")),
    ("data/tasks-s2.txt", include_str!("../../data/tasks-s2.txt")),
    ("data/tasks-s3.txt", include_str!("../../data/tasks-s3.txt")),
    ("data/tasks-s4.txt", include_str!("../../data/tasks-s4.txt")),
    ("data/tasks-s5.txt", include_str!("../../data/tasks-s5.txt")),
];

/// The nine sets, in the program's order.
pub const SETS: [&str; 9] = [
    "tasks 1 to 20 trained (10 share a plane)",
    "the 10 that share, trained",
    "control: 20 that share nothing, trained",
    "control: tasks 1 to 20, untrained",
    "tasks 1 to 20's true updates",
    "tasks 1 to 20's factors B alone",
    "the same B after a change of gauge",
    "control at ten: 10 that share nothing, trained",
    "control at ten: tasks 1 to 10, untrained",
];
/// The sets the picture can draw (from 0), and their short names.
pub const PICTURED: [(usize, &str); 3] = [(0, "ten sharing among twenty"), (2, "twenty sharing nothing"), (3, "twenty untrained")];
pub const REPS: usize = 5;
/// Tasks per picture, and columns per update.
pub const DRAWN: usize = 20;
pub const COLUMNS: usize = 8;

pub fn core() -> &'static str {
    section(SOURCE, "\"mf:\" u_se< \"Manifold\"", "# -- end of the core")
}

fn files() -> Vec<(String, String)> {
    RECORDS.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
}

/// What the page reads back at once, one array per line.
pub fn block_program() -> String {
    format!(
        "{}# -- what the page reads back, one array per line\nr_avel settings\nr_avel u:t_rained 0\nall := u:a_ll 0\nr_avel all\nr_avel u:o_vers all\nr_avel u:c_hance 0\nr_avel u:w_orked 0\n",
        core()
    )
}

/// The program that draws set j of repetition s (both from 1, as the program counts).
pub fn picture_program(s: usize, j: usize) -> String {
    format!("{}# -- one set drawn\nr_avel u:p_icture ({s}, {j})\n", core())
}

/// One repetition's 30 trained tasks summed up (the program's u:t_asks).
#[derive(Clone, Debug, PartialEq)]
pub struct Tasks {
    pub train: f64,
    pub held: f64,
    /// The largest distance from a task's fit's plane to its update's.
    pub fit_most: f64,
    /// The mean distance from a task's true plane, the 10 sharing and the 20 not.
    pub true_sharing: f64,
    pub true_nothing: f64,
    /// The largest |Delta - Delta*| / |Delta*|.
    pub relative_most: f64,
}

/// One set measured (the program's u:m_easure).
#[derive(Clone, Debug, PartialEq)]
pub struct Measure {
    pub shares: Vec<f64>,
    pub top2: f64,
    pub angles: (f64, f64),
    pub distance: f64,
    pub directions: f64,
}

impl Measure {
    fn of(v: &[f64]) -> Measure {
        Measure { shares: v[..8].to_vec(), top2: v[8], angles: (v[9], v[10]), distance: v[11], directions: v[12] }
    }
    pub fn numbers(&self) -> Vec<f64> {
        let mut v = self.shares.clone();
        v.extend([self.top2, self.angles.0, self.angles.1, self.distance, self.directions]);
        v
    }
}

/// A set over the five repetitions (the program's u:o_ver): smallest and largest.
#[derive(Clone, Debug, PartialEq)]
pub struct Over {
    pub top2: (f64, f64),
    pub distance: (f64, f64),
    pub directions: (f64, f64),
}

/// The procedure worked in full on repetition 1's first set.
#[derive(Clone, Debug, PartialEq)]
pub struct Worked {
    pub eigenvalues: Vec<f64>,
    pub total: f64,
    pub shares: Vec<f64>,
    pub added: Vec<f64>,
    pub directions: f64,
    /// The top two directions, 8 by 2, row by row.
    pub plane: Vec<f64>,
    pub angles: (f64, f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub settings: Vec<f64>,
    pub tasks: Vec<Tasks>,
    /// Repetition, then set.
    pub sets: Vec<Measure>,
    pub over: Vec<Over>,
    /// The mean and the smallest distance of 1000 random planes from the shared one.
    pub chance: (f64, f64),
    pub worked: Worked,
}

impl Block {
    /// Set j of repetition s (both from 0).
    pub fn set(&self, s: usize, j: usize) -> &Measure {
        &self.sets[s * SETS.len() + j]
    }
}

pub fn block() -> Result<Block, String> {
    let (out, _) = output_with(&files(), &block_program(), 6)?;
    let settings = numbers::<f64>(&out[0], 8)?;
    let t = numbers::<f64>(&out[1], REPS * 6)?;
    let a = numbers::<f64>(&out[2], REPS * SETS.len() * 13)?;
    let o = numbers::<f64>(&out[3], SETS.len() * 6)?;
    let c = numbers::<f64>(&out[4], 2)?;
    let w = numbers::<f64>(&out[5], 44)?;
    Ok(Block {
        settings,
        tasks: t
            .chunks(6)
            .map(|r| Tasks { train: r[0], held: r[1], fit_most: r[2], true_sharing: r[3], true_nothing: r[4], relative_most: r[5] })
            .collect(),
        sets: a.chunks(13).map(Measure::of).collect(),
        over: o.chunks(6).map(|r| Over { top2: (r[0], r[1]), distance: (r[2], r[3]), directions: (r[4], r[5]) }).collect(),
        chance: (c[0], c[1]),
        worked: Worked {
            eigenvalues: w[..8].to_vec(),
            total: w[8],
            shares: w[9..17].to_vec(),
            added: w[17..25].to_vec(),
            directions: w[25],
            plane: w[26..42].to_vec(),
            angles: (w[42], w[43]),
        },
    })
}

/// One set drawn: each update's 8 columns in the set's top three
/// directions (task by task, 20 tasks), and the shared plane's two
/// directions in the same coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub columns: Vec<[f64; 3]>,
    pub shared: [[f64; 3]; 2],
}

/// Set j of repetition s (both from 0).
pub fn picture(s: usize, j: usize) -> Result<Picture, String> {
    let (out, _) = output_with(&files(), &picture_program(s + 1, j + 1), 1)?;
    let v = numbers::<f64>(&out[0], DRAWN * 3 * COLUMNS + 6)?;
    let columns = v[..DRAWN * 3 * COLUMNS]
        .chunks(3 * COLUMNS)
        .flat_map(|t| (0..COLUMNS).map(move |c| [t[c], t[COLUMNS + c], t[2 * COLUMNS + c]]))
        .collect();
    let p = &v[DRAWN * 3 * COLUMNS..];
    Ok(Picture { columns, shared: [[p[0], p[2], p[4]], [p[1], p[3], p[5]]] })
}
