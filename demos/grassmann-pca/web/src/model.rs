//! The model: the demo's own X_eTaL program (grassmann-pca.xtl) run in
//! parts, its core followed by one `r_avel` line per array the page
//! shows: first the settings, the chance level, the worked step and the
//! plane in three dimensions; then each gap's 25 descents. Nothing here
//! computes a number: the page lays X_eTaL's out.

use microscope::run::{numbers, output, section};

pub const SOURCE: &str = include_str!("../../grassmann-pca.xtl");

pub fn core() -> &'static str {
    section(SOURCE, "\"mf:\" u_se< \"Manifold\"", "# -- end of the core")
}

/// What the page reads back first, one array per line.
pub const FIRST: [(&str, usize); 8] = [
    ("spectra", 18),
    ("u:c_hance 0", 2),
    ("u:w_orked 0", 56),
    ("planes", 96),
    ("planeTruth", 6),
    ("planeCorners", 192),
    ("truthCorners", 12),
    ("planeMiss", 16),
];

pub fn first_program() -> String {
    let mut s = format!("{}# -- what the page reads back first, one array per line\n", core());
    for (name, _) in FIRST {
        s += &format!("r_avel {name}\n");
    }
    s
}

/// What the page reads back for gap `g` (1 to 3).
pub fn gap_program(g: usize) -> String {
    format!(
        "{}# -- what the page reads back for gap {g}, one array per line\ngapRows := u:g_apRuns {g}\nr_avel gapRows\nr_avel u:r_eached 201 t_ake_2 gapRows\nr_avel u:l_ostAt 201 t_ake_2 gapRows\nr_avel u:s_ummary gapRows\n",
        core()
    )
}

/// The five methods, in the program's order.
pub const METHODS: [&str; 5] = [
    "flat step, not repaired",
    "flat step, repaired",
    "Riemannian step, QR retraction",
    "Riemannian step, exponential map",
    "conjugate gradient on the manifold",
];

/// The three gaps, in the program's order.
pub const GAPS: [&str; 3] = ["narrow gap (third over second 0.9)", "middle gap (0.67)", "wide gap (0.33)"];

pub const SEEDS: usize = 5;
pub const BUDGET: usize = 200;

pub type P3 = [f64; 3];

/// One step worked in full (matrices 6 by 2, row by row).
#[derive(Clone, Debug, PartialEq)]
pub struct Worked {
    pub y: Vec<f64>,
    pub gradient: Vec<f64>,
    pub tangent: Vec<f64>,
    pub s: Vec<f64>,
    pub cos: Vec<f64>,
    pub sin: Vec<f64>,
    pub y1: Vec<f64>,
    pub before: f64,
    pub after: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct First {
    /// The eigenvalues of each gap's covariance.
    pub spectra: Vec<Vec<f64>>,
    /// The mean and the smallest distance of 1000 random subspaces.
    pub chance: (f64, f64),
    pub worked: Worked,
    /// The 16 planes of the climb in three dimensions, each as its two columns.
    pub planes: Vec<[P3; 2]>,
    pub plane_truth: [P3; 2],
    /// Each plane drawn as a square: its four corners, and the answer's.
    pub corners: Vec<[P3; 4]>,
    pub truth_corners: [P3; 4],
    /// Each plane's distance to the answer's.
    pub plane_miss: Vec<f64>,
}

/// One descent: the distance to the answer at the start and after each
/// step (-1 once the span is lost), |Y'Y - I| and the spread at the end,
/// the steps to 1e-6 (201: not within the budget), the step the span
/// was lost at (201: never).
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub dists: Vec<f64>,
    pub off: f64,
    pub spread: f64,
    pub reached: usize,
    pub lost: usize,
}

/// A gap's 25 descents, method by method, seed by seed, and their summary.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub runs: Vec<Run>,
    pub fewest: Vec<f64>,
    pub most: Vec<f64>,
    pub worst_off: Vec<f64>,
    pub lost_seeds: Vec<f64>,
    pub retract_vs_exp: f64,
}

impl Gap {
    pub fn run(&self, method: usize, seed: usize) -> &Run {
        &self.runs[method * SEEDS + seed]
    }
}

/// A 3 by 2 matrix written row by row, as its two columns.
fn columns(v: &[f64]) -> [P3; 2] {
    [[v[0], v[2], v[4]], [v[1], v[3], v[5]]]
}

/// Four corners of three numbers each, in order.
fn square(v: &[f64]) -> [P3; 4] {
    std::array::from_fn(|k| [v[3 * k], v[3 * k + 1], v[3 * k + 2]])
}

pub fn first() -> Result<First, String> {
    let out = output(&first_program(), FIRST.len())?;
    let mut got = Vec::new();
    for (i, (name, n)) in FIRST.iter().enumerate() {
        got.push(numbers::<f64>(&out[i], *n).map_err(|e| format!("{name}: {e}"))?);
    }
    let w = &got[2];
    Ok(First {
        spectra: got[0].chunks(6).map(|c| c.to_vec()).collect(),
        chance: (got[1][0], got[1][1]),
        worked: Worked {
            y: w[0..12].to_vec(),
            gradient: w[12..24].to_vec(),
            tangent: w[24..36].to_vec(),
            s: w[36..38].to_vec(),
            cos: w[38..40].to_vec(),
            sin: w[40..42].to_vec(),
            y1: w[42..54].to_vec(),
            before: w[54],
            after: w[55],
        },
        planes: got[3].chunks(6).map(columns).collect(),
        plane_truth: columns(&got[4]),
        corners: got[5].chunks(12).map(square).collect(),
        truth_corners: square(&got[6]),
        plane_miss: got[7].clone(),
    })
}

pub fn gap(g: usize) -> Result<Gap, String> {
    let out = output(&gap_program(g), 4)?;
    let rows = numbers::<f64>(&out[0], 25 * 203)?;
    let reached = numbers::<f64>(&out[1], 25)?;
    let lost = numbers::<f64>(&out[2], 25)?;
    let sum = numbers::<f64>(&out[3], 21)?;
    let runs = (0..25)
        .map(|i| {
            let r = &rows[i * 203..(i + 1) * 203];
            Run { dists: r[..201].to_vec(), off: r[201], spread: r[202], reached: reached[i] as usize, lost: lost[i] as usize }
        })
        .collect();
    Ok(Gap {
        runs,
        fewest: sum[0..5].to_vec(),
        most: sum[5..10].to_vec(),
        worst_off: sum[10..15].to_vec(),
        lost_seeds: sum[15..20].to_vec(),
        retract_vs_exp: sum[20],
    })
}
