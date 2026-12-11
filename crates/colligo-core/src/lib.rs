//! Colligo's pure domain model. No storage, clocks, network, IDs or randomness
//! are acquired here. A host supplies verified identities, a round snapshot,
//! final object references and a trusted request-arrival time in UTC epoch ms.
#![forbid(unsafe_code)]
mod model;
mod rules;
pub use model::*;
pub use rules::*;
