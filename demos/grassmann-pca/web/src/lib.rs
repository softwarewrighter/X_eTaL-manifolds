//! PCA as descent on the Grassmann manifold in the browser: the demo's
//! own program (grassmann-pca.xtl) run in parts, its settings, the
//! worked step and the plane in three dimensions first, then each gap's
//! 25 descents after the page is drawn. On the shared teaching shell
//! and turning view. `model` is the model (tested natively), `text` the
//! words, `app` the page. Part 2 (the page opened at ?part=2): the
//! second program, grassmann-stream.xtl, reading the offline runs'
//! records; `stream` its model, `text2` its words, `part2` its page.

pub mod app;
pub mod model;
pub mod part2;
pub mod stream;
pub mod text;
pub mod text2;
