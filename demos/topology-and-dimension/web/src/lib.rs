//! Topology and dimension in the browser: the demo's own program
//! (topology-and-dimension.xtl) reading the offline runs' records and
//! measuring every trained model, the linked rings first and the rings
//! apart after; the rings drawn after each of a chosen model's maps, on
//! the shared teaching shell and turning view. `model` is the model
//! (tested natively), `text` the words, `app` the page. Part 2 (the page
//! opened at ?part=2): the second program, topology-graphs.xtl, reading
//! the offline runs' records; `graphs` its model, `text2` its words,
//! `part2` its page.

pub mod app;
pub mod graphs;
pub mod model;
pub mod part2;
pub mod text;
pub mod text2;
