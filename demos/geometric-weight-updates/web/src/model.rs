//! The model: the demo's own X_eTaL program
//! (geometric-weight-updates.xtl) run in parts, its core followed by one
//! `r_avel` line per array the page shows: first the settings, the
//! chance level, the worked step, the gauge worked and the picture in
//! three dimensions; then each way's five runs. Nothing here computes a
//! number: the page lays X_eTaL's out.

use microscope::run::{numbers, output, section};

pub const SOURCE: &str = include_str!("../../geometric-weight-updates.xtl");

pub fn core() -> &'static str {
    section(SOURCE, "\"mf:\" u_se< \"Manifold\"", "# -- end of the core")
}

/// What the page reads back first, one array per line.
pub const FIRST: [(&str, usize); 8] = [
    ("counts", 24),
    ("lossFit", 1),
    ("truth u:m_iss fit", 1),
    ("u:c_hance 0", 2),
    ("u:w_orked 0", 86),
    ("u:g_auged 0", 5),
    ("toy", 144),
    ("line", 3),
];

pub fn first_program() -> String {
    let mut s = format!("{}# -- what the page reads back first, one array per line\n", core());
    for (name, _) in FIRST {
        s += &format!("r_avel {name}\n");
    }
    s
}

/// What the page reads back for way `k` (1 to 8).
pub fn way_program(k: usize) -> String {
    format!(
        "{}# -- what the page reads back for way {k}, one array per line\nwayRows := u:w_ay {k}\nr_avel wayRows\nr_avel u:s_ummary wayRows\n",
        core()
    )
}

/// The eight ways, in the program's order.
pub const WAYS: [&str; 8] = [
    "free factors",
    "free factors, gauge changed at the start",
    "a fixed random column space",
    "a Stiefel basis",
    "the Grassmann step, coefficients solved",
    "a rank that grows, threshold 0.25",
    "a rank that grows, threshold 0.01",
    "reference: the true column space, fixed",
];

pub const SEEDS: usize = 5;
pub const BUDGET: usize = 400;
/// The numbers of one run: losses, distances and ranks at each of the
/// budget's steps and the start, then 8 at the end.
pub const ROW: usize = 3 * (BUDGET + 1) + 8;

pub type P3 = [f64; 3];

/// One Grassmann step worked in full (8 by 2 and 2 by 8 matrices, row by row).
#[derive(Clone, Debug, PartialEq)]
pub struct Worked {
    pub u0: Vec<f64>,
    pub c: Vec<f64>,
    pub grad: Vec<f64>,
    pub tangent: Vec<f64>,
    pub s: Vec<f64>,
    pub u1: Vec<f64>,
    pub loss: (f64, f64),
    pub miss: (f64, f64),
}

/// The gauge worked: (B, A) and (B R, R^-1 A), R = diag(2, 0.5).
#[derive(Clone, Debug, PartialEq)]
pub struct Gauged {
    /// |B A - (B R)(R^-1 A)|.
    pub gap: f64,
    pub balance: (f64, f64),
    pub norm_b: (f64, f64),
}

/// One frame of the picture in three dimensions.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// The free factors' column b.
    pub b: P3,
    /// The Grassmann step's unit column u.
    pub u: P3,
    pub angle_b: f64,
    pub angle_u: f64,
    pub len_b: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct First {
    /// The numbers stored, free to move and solved, per way.
    pub counts: [Vec<f64>; 3],
    pub loss_fit: f64,
    /// The fit's plane (the closest of rank 2) and its distance from the true plane.
    pub fit_miss: f64,
    /// The mean and the smallest distance of 1000 random planes from the true one.
    pub chance: (f64, f64),
    pub worked: Worked,
    pub gauged: Gauged,
    pub frames: Vec<Frame>,
    pub line: P3,
}

/// One run: step by step, then at the end.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub loss: Vec<f64>,
    pub miss: Vec<f64>,
    pub rank: Vec<f64>,
    pub held: f64,
    pub fit_miss: f64,
    pub balance: f64,
    pub norm_b: f64,
    pub norm_a: f64,
    pub off: f64,
    pub gap: f64,
    pub balance0: f64,
}

/// A way's five runs summed up (`u:s_ummary`).
#[derive(Clone, Debug, PartialEq)]
pub struct Summary {
    pub loss: f64,
    pub held: f64,
    pub miss: (f64, f64),
    pub fit_miss: f64,
    pub steps: (f64, f64),
    pub balance0: (f64, f64),
    pub balance: (f64, f64),
    pub off: f64,
    pub rank: (f64, f64),
    pub gap: f64,
}

impl Summary {
    pub fn of(v: &[f64]) -> Summary {
        Summary {
            loss: v[0],
            held: v[1],
            miss: (v[2], v[3]),
            fit_miss: v[4],
            steps: (v[5], v[6]),
            balance0: (v[7], v[8]),
            balance: (v[9], v[10]),
            off: v[11],
            rank: (v[12], v[13]),
            gap: v[14],
        }
    }
    /// The 17 numbers in the program's order.
    pub fn numbers(&self) -> Vec<f64> {
        vec![
            self.loss, self.held, self.miss.0, self.miss.1, self.fit_miss, self.steps.0, self.steps.1, self.balance0.0, self.balance0.1, self.balance.0,
            self.balance.1, self.off, self.rank.0, self.rank.1, self.gap,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub runs: Vec<Run>,
    pub summary: Summary,
}

fn p3(v: &[f64]) -> P3 {
    [v[0], v[1], v[2]]
}

pub fn first() -> Result<First, String> {
    let out = output(&first_program(), FIRST.len())?;
    let mut got = Vec::new();
    for (i, (name, n)) in FIRST.iter().enumerate() {
        got.push(numbers::<f64>(&out[i], *n).map_err(|e| format!("{name}: {e}"))?);
    }
    let w = &got[4];
    let g = &got[5];
    Ok(First {
        counts: [got[0][0..8].to_vec(), got[0][8..16].to_vec(), got[0][16..24].to_vec()],
        loss_fit: got[1][0],
        fit_miss: got[2][0],
        chance: (got[3][0], got[3][1]),
        worked: Worked {
            u0: w[0..16].to_vec(),
            c: w[16..32].to_vec(),
            grad: w[32..48].to_vec(),
            tangent: w[48..64].to_vec(),
            s: w[64..66].to_vec(),
            u1: w[66..82].to_vec(),
            loss: (w[82], w[83]),
            miss: (w[84], w[85]),
        },
        gauged: Gauged { gap: g[0], balance: (g[1], g[2]), norm_b: (g[3], g[4]) },
        frames: got[6].chunks(9).map(|f| Frame { b: p3(&f[0..3]), u: p3(&f[3..6]), angle_b: f[6], angle_u: f[7], len_b: f[8] }).collect(),
        line: p3(&got[7]),
    })
}

pub fn run_of(r: &[f64]) -> Run {
    let n = BUDGET + 1;
    let e = &r[3 * n..];
    Run {
        loss: r[..n].to_vec(),
        miss: r[n..2 * n].to_vec(),
        rank: r[2 * n..3 * n].to_vec(),
        held: e[0],
        fit_miss: e[1],
        balance: e[2],
        norm_b: e[3],
        norm_a: e[4],
        off: e[5],
        gap: e[6],
        balance0: e[7],
    }
}

/// Way `k` (1 to 8): its five runs and their summary.
pub fn way(k: usize) -> Result<Way, String> {
    let out = output(&way_program(k), 2)?;
    let rows = numbers::<f64>(&out[0], SEEDS * ROW)?;
    let sum = numbers::<f64>(&out[1], 15)?;
    Ok(Way { runs: rows.chunks(ROW).map(run_of).collect(), summary: Summary::of(&sum) })
}
