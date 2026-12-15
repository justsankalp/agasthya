//! Shared code for the two apps built from this crate:
//! - `fpo-fig` (src/main.rs): the organizers' offline-first attendance + minutes app
//! - `master` (src/bin/master.rs): the master organizers' read-only view of every FPO
pub mod gh;
pub mod i18n;
pub mod kn;
pub mod master;
pub mod model;
pub mod search;
pub mod state;
pub mod sync;
pub mod util;
pub mod views;
