//! People who each live for themselves, quarter by quarter.
//!
//! The design is `econ_agent_design.md` at the root of the repository. This
//! crate holds the agents only: prices, pay and illness are handed in for
//! each place (`Conditions`), and what its people did comes back (`Answer`).
//! It needs none of the other crates.
//!
//! Built so far, step 1: people age, work, eat, fall ill, have children, die
//! and are inherited from, and how satisfied each one is is worked out.
//! Nobody decides anything yet.

pub mod conditions;
pub mod country;
pub mod founding;
mod kin;
mod lanes;
mod life;
pub mod luck;
pub mod person;
pub mod place;
pub mod settings;
pub mod totals;

pub use conditions::{Answer, Conditions};
pub use country::Country;
pub use person::Person;
pub use place::{Home, Place};
pub use settings::Settings;
pub use totals::Totals;
