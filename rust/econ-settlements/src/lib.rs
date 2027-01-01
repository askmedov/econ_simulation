//! Settlements that house people, build, grow and shrink.
//!
//! The design is `settlement_design.md` at the root of the repository. The
//! people are those of `econ-agents`, who each decide for themselves. A
//! settlement hands in what is local to their place (homes, jobs, what a job
//! pays there, illness, prices) in place of that crate's `StandIn`, and takes
//! in how many came of it. What isn't local (what food or a craftsman's work
//! is worth in the country) still comes from outside.
//!
//! Built so far, steps 1 to 3: the land and the industries places live off,
//! homes, buildings, kinds from a roadside house to a major city, what crowding
//! costs, a purse that pays for upkeep and new works, and councils of real
//! people who decide on both. Who has how much of a say comes about by itself
//! ([`say`]); a place tells what happened in it ([`chronicle`]).
//!
//! Mills, healer's houses and schools belong to the purse or to people of the
//! place, who take a price for them. Each council decides which, and what the
//! purse pays for ([`services`]).
//!
//! Some of the people turn to crime. A place hires guards against it and
//! punishes as hard as those who govern would have it ([`order`]); robbers go
//! about in bands ([`raids`]). Who turns to crime is for the agents to decide.
//! Until they do, [`tempted`] stands in.

pub mod building;
pub mod chronicle;
pub mod council;
pub mod industry;
pub mod kind;
pub mod land;
pub mod order;
pub mod payments;
pub mod raids;
pub mod reach;
pub mod say;
pub mod services;
pub mod settings;
pub mod settlement;
pub mod settlements;
pub mod tempted;
pub mod world;

pub use building::Building;
pub use council::Council;
pub use industry::Industry;
pub use kind::Kind;
pub use land::Terrain;
pub use say::{Rule, Source};
pub use settings::Settings;
pub use settlement::{Purse, Settlement};
pub use settlements::{Census, Settlements};
pub use world::World;
