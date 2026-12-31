//! Settlements that house people, build, grow and shrink.
//!
//! The design is `settlement_design.md` at the root of the repository. The
//! people are those of `econ-agents`, who each decide for themselves. A
//! settlement hands in what is local to their place (homes, jobs, what a job
//! pays there, illness, prices) in place of that crate's `StandIn`, and takes
//! in how many came of it. What isn't local (what food or a craftsman's work
//! is worth in the country) still comes from outside.
//!
//! Built so far, step 1: land, homes, buildings, kinds from a roadside house to
//! a major city, what a place lives off, and what crowding costs. There is no
//! purse and no council yet: neighbours give some days a year to what their
//! place lacks, in an order that is always the same.

pub mod building;
pub mod kind;
pub mod reach;
pub mod settings;
pub mod settlement;
pub mod settlements;
pub mod world;

pub use building::Building;
pub use kind::Kind;
pub use settings::Settings;
pub use settlement::Settlement;
pub use settlements::{Census, Settlements};
pub use world::World;
