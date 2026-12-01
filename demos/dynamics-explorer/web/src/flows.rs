//! The model of part 2: the demo's second X_eTaL program
//! (dynamics-flows.xtl) run once, its core followed by one `r_avel`
//! line per array the page shows, with the preset and the offline
//! runs' records (data/, written by train/train.sh from the same
//! program) put where the program's `[]N_GET` reads them. The core
//! reads the trained weights back and trains each run's first epochs
//! again to check them; nothing here computes a number.

use microscope::run::{numbers, output_with, section};

pub const SOURCE: &str = include_str!("../../dynamics-flows.xtl");
pub const PRESET: &str = include_str!("../../presets/flows.txt");
pub const PRESET_PATH: &str = "presets/flows.txt";
pub const RUNS: &str = include_str!("../../data/runs.txt");

/// The offline runs' records, as the program reads them.
pub const RECORDS: [(&str, &str); 5] = [
    ("data/flows-flat.txt", include_str!("../../data/flows-flat.txt")),
    ("data/flows-repaired.txt", include_str!("../../data/flows-repaired.txt")),
    ("data/flows-sphere.txt", include_str!("../../data/flows-sphere.txt")),
    ("data/flows-circle.txt", include_str!("../../data/flows-circle.txt")),
    ("data/flows-lift.txt", include_str!("../../data/flows-lift.txt")),
];

pub fn core() -> &'static str {
    section(SOURCE, "\"mf:\" u_se< \"Manifold\"", "# -- end of the core")
}

/// The three ways of part 2's comparison, in the program's order.
pub const KINDS: [&str; 3] = ["flat", "flat, put back at the end", "held to the sphere"];

/// What the page reads back, in order, with its count (from the preset:
/// 60 points, 6 steps, 300 epochs, a map of 12 by 5, 8 points on the
/// circle and 20 steps there).
pub const PRINTED: [(&str, usize); 40] = [
    ("preset", 21),
    ("gradientGaps", 3),
    ("pageGap", 1),
    ("y", 60),
    ("train", 45),
    ("held", 15),
    ("lossFlat", 301),
    ("lossRep", 301),
    ("lossSph", 301),
    ("lossCircle", 301),
    ("lossLift", 301),
    ("rowFlat", 4),
    ("rowRep", 4),
    ("rowSph", 4),
    ("offFlat", 14),
    ("offRep", 14),
    ("offSph", 14),
    ("cost", 3),
    ("statesFlat", 7 * 60 * 3),
    ("statesRep", 7 * 60 * 3),
    ("statesSph", 7 * 60 * 3),
    ("lonLatFlat", 7 * 60 * 2),
    ("lonLatRep", 7 * 60 * 2),
    ("lonLatSph", 7 * 60 * 2),
    ("LL", 60 * 2),
    ("mapFlat", 60 * 2),
    ("mapRep", 60 * 2),
    ("mapSph", 60 * 2),
    ("normalFlat", 60),
    ("normalRep", 60),
    ("parallels", 125 * 3),
    ("meridians", 300 * 3),
    ("cy", 8),
    ("statesCircle", 21 * 8 * 3),
    ("statesLift", 21 * 8 * 3),
    ("statesWritten", 21 * 8 * 3),
    ("orderKept", 21),
    ("circleRow", 6),
    ("writtenSeparates", 1),
    ("circleField", 1),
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

pub type P3 = [f64; 3];

/// The preset, as the program read it.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub data_seed: usize,
    pub classes: usize,
    pub per: usize,
    pub cone: f64,
    pub split_seed: usize,
    pub hidden: usize,
    pub steps: usize,
    pub step: f64,
    pub weight_seed: usize,
    pub scale: f64,
    pub rate: f64,
    pub epochs: usize,
    pub circle_points: usize,
    pub circle_steps: usize,
    pub circle_step: f64,
    pub circle_epochs: usize,
    pub circle_rate: f64,
    pub lats: usize,
    pub longs: usize,
    pub tol: f64,
    pub page_epochs: usize,
}

/// One of the three ways, trained: its loss by epoch, its row (loss and accuracy on the training, then the held-out points), how far from the sphere by step (largest, mean), every point's state by step, and the learned field on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub loss: Vec<f64>,
    pub train_loss: f64,
    pub train_accuracy: f64,
    pub held_loss: f64,
    pub held_accuracy: f64,
    pub off_largest: Vec<f64>,
    pub off_mean: Vec<f64>,
    /// states[step][point].
    pub states: Vec<Vec<P3>>,
    /// lon_lat[step][point], in radians.
    pub lon_lat: Vec<Vec<[f64; 2]>>,
    /// The field's part along the sphere at each map point, east and north.
    pub map: Vec<[f64; 2]>,
    /// For the flat ways, the field's part along the point at each map point (what takes a step off the sphere).
    pub normal: Vec<f64>,
    /// Multiplies per point for one run of the flow.
    pub cost: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Flows {
    pub preset: Preset,
    pub gradient_gaps: [f64; 3],
    pub page_gap: f64,
    pub y: Vec<usize>,
    pub train: Vec<usize>,
    pub held: Vec<usize>,
    pub ways: Vec<Way>,
    /// The map's points, longitude and latitude.
    pub map_points: Vec<[f64; 2]>,
    pub parallels: Vec<Vec<P3>>,
    pub meridians: Vec<Vec<P3>>,
    /// The circle: the classes, then the states by step of the learned run held to the circle, the learned run held to the sphere, and the written field.
    pub circle_classes: Vec<usize>,
    pub circle: Vec<Vec<P3>>,
    pub lift: Vec<Vec<P3>>,
    pub written: Vec<Vec<P3>>,
    pub circle_loss: Vec<f64>,
    pub lift_loss: Vec<f64>,
    pub order_kept: Vec<bool>,
    /// The loss and accuracy held to the circle, whether the order was kept throughout, the loss and accuracy held to the sphere, the largest |z| there.
    pub circle_row: [f64; 6],
    pub written_separates: f64,
    pub circle_field: f64,
}

fn rows3(v: &[f64]) -> Vec<P3> {
    v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect()
}

fn blocks<T: Clone>(v: Vec<T>, per: usize) -> Vec<Vec<T>> {
    v.chunks(per).map(|c| c.to_vec()).collect()
}

pub fn run() -> Result<Flows, String> {
    let mut files = vec![(PRESET_PATH.to_string(), PRESET.to_string())];
    files.extend(RECORDS.iter().map(|(p, t)| (p.to_string(), t.to_string())));
    let (out, _) = output_with(&files, &program(), PRINTED.len())?;
    let mut got = std::collections::HashMap::new();
    for (i, (name, n)) in PRINTED.iter().enumerate() {
        got.insert(*name, numbers::<f64>(&out[i], *n).map_err(|e| format!("{name}: {e}"))?);
    }
    let v = |name: &str| got[name].as_slice();
    let pr = v("preset");
    let preset = Preset {
        data_seed: pr[0] as usize,
        classes: pr[1] as usize,
        per: pr[2] as usize,
        cone: pr[3],
        split_seed: pr[4] as usize,
        hidden: pr[5] as usize,
        steps: pr[6] as usize,
        step: pr[7],
        weight_seed: pr[8] as usize,
        scale: pr[9],
        rate: pr[10],
        epochs: pr[11] as usize,
        circle_points: pr[12] as usize,
        circle_steps: pr[13] as usize,
        circle_step: pr[14],
        circle_epochs: pr[15] as usize,
        circle_rate: pr[16],
        lats: pr[17] as usize,
        longs: pr[18] as usize,
        tol: pr[19],
        page_epochs: pr[20] as usize,
    };
    let m = v("y").len();
    let k1 = preset.steps + 1;
    let way = |s: &str, i: usize| {
        let row = v(&format!("row{s}"));
        let off = v(&format!("off{s}"));
        let ll: Vec<[f64; 2]> = v(&format!("lonLat{s}")).chunks(2).map(|c| [c[0], c[1]]).collect();
        Way {
            loss: v(&format!("loss{s}")).to_vec(),
            train_loss: row[0],
            train_accuracy: row[1],
            held_loss: row[2],
            held_accuracy: row[3],
            off_largest: off[..k1].to_vec(),
            off_mean: off[k1..].to_vec(),
            states: blocks(rows3(v(&format!("states{s}"))), m),
            lon_lat: blocks(ll, m),
            map: v(&format!("map{s}")).chunks(2).map(|c| [c[0], c[1]]).collect(),
            normal: if s == "Sph" { vec![] } else { v(&format!("normal{s}")).to_vec() },
            cost: v("cost")[i],
        }
    };
    let cn = preset.circle_points;
    Ok(Flows {
        gradient_gaps: std::array::from_fn(|i| v("gradientGaps")[i]),
        page_gap: v("pageGap")[0],
        y: v("y").iter().map(|x| *x as usize).collect(),
        train: v("train").iter().map(|x| *x as usize).collect(),
        held: v("held").iter().map(|x| *x as usize).collect(),
        ways: vec![way("Flat", 0), way("Rep", 1), way("Sph", 2)],
        map_points: v("LL").chunks(2).map(|c| [c[0], c[1]]).collect(),
        parallels: blocks(rows3(v("parallels")), 25),
        meridians: blocks(rows3(v("meridians")), 25),
        circle_classes: v("cy").iter().map(|x| *x as usize).collect(),
        circle: blocks(rows3(v("statesCircle")), cn),
        lift: blocks(rows3(v("statesLift")), cn),
        written: blocks(rows3(v("statesWritten")), cn),
        circle_loss: v("lossCircle").to_vec(),
        lift_loss: v("lossLift").to_vec(),
        order_kept: v("orderKept").iter().map(|x| *x == 1.0).collect(),
        circle_row: std::array::from_fn(|i| v("circleRow")[i]),
        written_separates: v("writtenSeparates")[0],
        circle_field: v("circleField")[0],
        preset,
    })
}
