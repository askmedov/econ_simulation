//! People who each live for themselves, quarter by quarter.
//!
//! The design is `econ_agent_design.md` at the root of the repository. This
//! crate holds the agents only: prices, pay and illness are handed in for
//! each place (`Conditions`), and what its people did comes back (`Answer`).
//! It needs none of the other crates.
//!
//! Built so far, steps 1 to 3: people age, work, eat, fall ill, have
//! children, die and are inherited from, and how satisfied each one is is
//! worked out. Each decides whether to see a healer, how much to save, and
//! whether to change trade or move to another place.

pub mod conditions;
pub mod country;
mod decide;
pub mod founding;
mod kin;
mod lanes;
mod life;
pub mod luck;
mod marrying;
pub mod moving;
pub mod person;
pub mod place;
mod satisfaction;
pub mod settings;
mod settle;
pub mod stand_in;
pub mod totals;

pub use conditions::{Answer, Conditions};
pub use country::Country;
pub use person::Person;
pub use place::{Home, Place};
pub use settings::Settings;
pub use stand_in::StandIn;
pub use totals::Totals;
