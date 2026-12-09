//! The model: the demo's own X_eTaL program (platos-key.xtl) run once,
//! its core followed by one `r_avel` line per array the page shows.
//! Nothing here computes a number: the page lays X_eTaL's out.

use microscope::run::{numbers, output, section};

pub const SOURCE: &str = include_str!("../../platos-key.xtl");

pub fn core() -> &'static str {
    section(SOURCE, "\"mx:\" u_se< \"Matrix\"", "# -- end of the core")
}

pub const PRINTED: [(&str, usize); 28] = [
    ("mu", 2),
    ("zc", 8),
    ("squares", 1),
    ("norm", 1),
    ("flat", 8),
    ("flatWide", 8),
    ("flatB", 8),
    ("flatR", 8),
    ("flatProbe", 4),
    ("flatProbeB", 4),
    ("flatProbeR", 4),
    ("flatFits", 8),
    ("flatMapped", 16),
    ("errors", 20),
    ("keyFacts", 10),
    ("mapped", 360),
    ("recipients", 360),
    ("donors", 360),
    ("rankSing", 3),
    ("rankCut", 1),
    ("sweep", 6),
    ("kept", 6),
    ("chain", 4),
    ("chainMapped", 36),
    ("pc", 18),
    ("flatScale", 1),
    ("uncut", 4),
    ("scales", 10),
];

pub fn tail() -> String {
    let mut s = String::from("# -- what the page reads back, one array per line\n");
    for (name, _) in PRINTED {
        s += &format!("r_avel {name}\n");
    }
    s
}

pub fn program() -> String {
    format!("{}{}", core(), tail())
}

pub type P2 = [f64; 2];
pub type P3 = [f64; 3];

/// The five constructed recipients, in the program's order.
pub const CASES: [&str; 5] = [
    "a rotation and a scale",
    "the same, with noise",
    "a reflection",
    "a general linear map",
    "a rank-deficient donor",
];

/// The four maps, in the program's order.
pub const MAPS: [&str; 4] = ["Plato's Key (rotation, ratio of spreads)", "rotation, least-squares scale", "ridge, lambda 1", "no alignment"];

/// The four two-dimensional fits, in the program's order.
pub const FLAT_FITS: [&str; 4] = [
    "closed form, the turned recipient",
    "SVD, the turned recipient",
    "closed form, the reflected recipient",
    "SVD, the reflected recipient",
];

/// One constructed case: the donor's and recipient's keys (24 facts,
/// three coordinates), the held-out facts mapped by each map.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub donor: Vec<P3>,
    pub recipient: Vec<P3>,
    /// mapped[m][j]: the j-th held-out fact under map m.
    pub mapped: Vec<Vec<P3>>,
    /// The error of each map on the held-out facts.
    pub errors: Vec<f64>,
    /// The key's scale and |R'R - I|.
    pub scale: f64,
    pub defect: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Alignment {
    /// The worked centering: the row means, the centered 2 by 4, the sum of squares, the norm.
    pub mu: Vec<f64>,
    pub zc: Vec<f64>,
    pub squares: f64,
    pub norm: f64,
    /// The plane: the document's donor, the wider donor, the turned and reflected recipients (4 points each), the probes (2 each).
    pub flat: Vec<P2>,
    pub flat_wide: Vec<P2>,
    pub flat_b: Vec<P2>,
    pub flat_r: Vec<P2>,
    pub probe: Vec<P2>,
    pub probe_b: Vec<P2>,
    pub probe_r: Vec<P2>,
    /// Per fit (closed form and SVD, turned and reflected): |W - true W|, the error on the probes.
    pub flat_fits: Vec<(f64, f64)>,
    /// Per fit, the two probes mapped.
    pub flat_mapped: Vec<Vec<P2>>,
    pub flat_scale: f64,
    pub cases: Vec<Case>,
    pub rank_sing: Vec<f64>,
    pub rank_cut: usize,
    /// The flat donor's map uncut: the cut key's error, the uncut map's, its |R'R - I|, |W uncut - W cut|.
    pub uncut: Vec<f64>,
    /// Per recipient: (the ratio of spreads, the least-squares scale).
    pub scales: Vec<(f64, f64)>,
    pub sweep: Vec<f64>,
    pub kept: Vec<f64>,
    /// |composed - in turn|, the chain's error, A to C's error, how far the two land apart.
    pub chain: Vec<f64>,
    /// The held-out facts in C, by the chain and by A to C directly.
    pub chain_mapped: (Vec<P3>, Vec<P3>),
    pub chain_truth: Vec<P3>,
}

/// The columns of a d by n matrix given row-major, as points.
fn columns<const D: usize>(v: &[f64], n: usize) -> Vec<[f64; D]> {
    (0..n).map(|j| std::array::from_fn(|i| v[i * n + j])).collect()
}

pub fn run() -> Result<Alignment, String> {
    let out = output(&program(), PRINTED.len())?;
    let mut got = std::collections::HashMap::new();
    for (i, (name, n)) in PRINTED.iter().enumerate() {
        got.insert(*name, numbers::<f64>(&out[i], *n).map_err(|e| format!("{name}: {e}"))?);
    }
    let v = |name: &str| got[name].as_slice();
    let fits = v("flatFits");
    let errors = v("errors");
    let facts = v("keyFacts");
    let cases = (0..5)
        .map(|c| {
            let rows = |m: &[f64]| m[c * 72..(c + 1) * 72].to_vec();
            let mapped = &v("mapped")[c * 72..(c + 1) * 72];
            Case {
                donor: columns(&rows(v("donors")), 24),
                recipient: columns(&rows(v("recipients")), 24),
                mapped: (0..4).map(|m| columns(&mapped[m * 18..(m + 1) * 18], 6)).collect(),
                errors: errors[c * 4..(c + 1) * 4].to_vec(),
                scale: facts[c * 2],
                defect: facts[c * 2 + 1],
            }
        })
        .collect();
    let fm = v("flatMapped");
    let cm = v("chainMapped");
    Ok(Alignment {
        mu: v("mu").to_vec(),
        zc: v("zc").to_vec(),
        squares: v("squares")[0],
        norm: v("norm")[0],
        flat: columns(v("flat"), 4),
        flat_wide: columns(v("flatWide"), 4),
        flat_b: columns(v("flatB"), 4),
        flat_r: columns(v("flatR"), 4),
        probe: columns(v("flatProbe"), 2),
        probe_b: columns(v("flatProbeB"), 2),
        probe_r: columns(v("flatProbeR"), 2),
        flat_fits: (0..4).map(|k| (fits[k * 2], fits[k * 2 + 1])).collect(),
        flat_mapped: (0..4).map(|k| columns(&fm[k * 4..(k + 1) * 4], 2)).collect(),
        flat_scale: v("flatScale")[0],
        cases,
        rank_sing: v("rankSing").to_vec(),
        rank_cut: v("rankCut")[0] as usize,
        uncut: v("uncut").to_vec(),
        scales: (0..5).map(|c| (v("scales")[c * 2], v("scales")[c * 2 + 1])).collect(),
        sweep: v("sweep").to_vec(),
        kept: v("kept").to_vec(),
        chain: v("chain").to_vec(),
        chain_mapped: (columns(&cm[..18], 6), columns(&cm[18..], 6)),
        chain_truth: columns(v("pc"), 6),
    })
}
