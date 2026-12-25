//! holonomy-consensus: a zero-holonomy consistency check for fleets
//!
//! Give every tile (agent) a transform. Multiply the transforms around each
//! cycle of the neighbor graph. If every product is the identity, the check
//! passes; if not, bisect the cycle to find the tile that is off.
//!
//! ```text
//! Hol(γ) = Πᵢ gᵢ (product of holonomy matrices around the cycle)
//! ```
//!
//! This is a check on data already gathered in one place. It is not a
//! distributed consensus protocol and it is not Byzantine fault tolerant.
//! See [`HolonomyConsensus::check_consensus`] for what it does and does not
//! detect.

// Matrix code reads better with indices.
#![allow(clippy::needless_range_loop)]

#[cfg(test)]
pub mod benchmarks;
pub mod cohomology;
pub mod consensus;
pub mod constraints;
mod cycles;
pub mod encoding;
pub mod lifecycle;
pub mod trust_lifecycle;
pub mod zhc_gl9;

pub use constraints::{sat8, ConstraintResult, HolonomyBounds};

pub use cohomology::{EmergenceDetector, EmergenceResult};
pub use consensus::{ConsensusResult, ConsensusTile, HolonomyConsensus, HolonomyMatrix};
pub use encoding::{Pythagorean48, Vector48};
pub use lifecycle::{LamportClock, RetractionReason, TrustState};
pub use trust_lifecycle::{LifecycleError, TrustPool, TrustTile};

/// The number of directions in [`Vector48`].
pub const DIRECTION_COUNT: usize = 48;

/// Maximum neighbor count for rigidity (Laman's theorem: 2V - 3)
pub const MAX_RIGID_NEIGHBORS: usize = 12;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
