//! Plato's Key in the browser. Part 1 (the page as first opened): the
//! demo's own program (platos-key.xtl) run once; the maps fitted on
//! constructed keys, the recipients drawn turning with the held-out
//! keys and where each map sends the donor's, the rank sweep and the
//! chain. Part 2 (the page opened at ?part=2): the second program
//! (platos-transfer.xtl) run once per seed on the offline trainings'
//! records; memory carried from one trained network to another under
//! each map and control. Both on the shared teaching shell and turning
//! view. `micro` and `transfer` are the models (tested natively);
//! `text` and `text2` the words; `app` and `part2` the pages.

pub mod app;
pub mod micro;
pub mod part2;
pub mod text;
pub mod text2;
pub mod transfer;
