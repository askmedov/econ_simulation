//! People who each live for themselves, quarter by quarter.
//!
//! The design is `econ_agent_design.md` at the root of the repository. This
//! crate holds the agents only: prices, pay and illness are handed in for
//! each place (`Conditions`), and what its people did comes back (`Answer`).
//! It needs none of the other crates.
//!
//! People age, work, eat, fall ill, die and are inherited from, and how
//! satisfied each one is is worked out. Each decides whether to see a healer,
//! how much to save and to rest, whether to study, to change trade or to move
//! to another place, whom to marry and whether to have children.
//!
//! What they feel about being governed is worked out too, and some hold an
//! office. What they do about it together is not decided here.
//!
//! What is handed in can be changed by a `Script`, and the same country lived
//! with and without it (`compare`).

pub mod compare;
pub mod conditions;
pub mod country;
mod crime;
mod decide;
mod finding;
pub mod founding;
mod kin;
mod lanes;
mod life;
pub mod luck;
mod marrying;
pub mod moving;
pub mod person;
pub mod place;
mod prospects;
mod satisfaction;
pub mod script;
pub mod settings;
mod settle;
pub mod stand_in;
pub mod totals;
pub mod year;

pub use conditions::{Answer, Conditions, LeftOffice, Payment};
pub use country::Country;
pub use person::Person;
pub use place::{Home, Place};
pub use prospects::Prospects;
pub use script::Script;
pub use settings::Settings;
pub use stand_in::StandIn;
pub use totals::Totals;
