//! SolarX-1D. Public types use named engineering units. The solver uses SI.
#![forbid(unsafe_code)]
mod dynamics;
mod models;
pub use models::*;
mod input;
pub use input::*;

pub const Q: f64 = 1.602176634e-19;
pub const KB: f64 = 1.380649e-23;
pub const EPS0: f64 = 8.8541878188e-12;
pub const HC: f64 = 6.62607015e-34 * 299792458.0;
mod band;
mod solver;
mod transport;
pub use solver::Diagnostics;
mod run;
pub use run::*;
mod batch;
pub use batch::*;
#[cfg(feature = "python")]
mod python;
