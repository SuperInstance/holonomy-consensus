//! Zero-holonomy check: do the transforms around each cycle multiply to the
//! identity?
//!
//! This is a consistency check on data already gathered in one place. It sends
//! no messages and it is not Byzantine fault tolerant: a tile that reports a
//! false matrix, such as the identity, passes.

use crate::cycles::fundamental_cycles;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A holonomy matrix (3x3 rotation)
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct HolonomyMatrix(pub [[f64; 3]; 3]);

impl HolonomyMatrix {
    pub fn identity() -> Self {
        Self([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
    }

    /// Rotation by `angle` radians about `axis`, which is normalized first.
    /// A zero axis gives the identity.
    pub fn from_rotation(axis: [f64; 3], angle: f64) -> Self {
        let length = axis[0].hypot(axis[1]).hypot(axis[2]);
        if length == 0.0 {
            return Self::identity();
        }
        let (sin, cos) = angle.sin_cos();
        let [x, y, z] = axis.map(|c| c / length);
        let t = 1.0 - cos;

        Self([
            [t * x * x + cos, t * x * y - sin * z, t * x * z + sin * y],
            [t * x * y + sin * z, t * y * y + cos, t * y * z - sin * x],
            [t * x * z - sin * y, t * y * z + sin * x, t * z * z + cos],
        ])
    }

    /// Multiply two holonomy matrices (composition)
    pub fn multiply(&self, other: &HolonomyMatrix) -> Self {
        let mut result = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                for k in 0..3 {
                    result[i][j] += self.0[i][k] * other.0[k][j];
                }
            }
        }
        Self(result)
    }

    /// Compute deviation from identity (norm of (M - I)). Infinity if any
    /// entry is NaN.
    pub fn deviation(&self) -> f64 {
        let mut sum = 0.0;
        for i in 0..3 {
            for j in 0..3 {
                let d = self.0[i][j] - if i == j { 1.0 } else { 0.0 };
                sum += d * d;
            }
        }
        if sum.is_nan() {
            f64::INFINITY
        } else {
            sum.sqrt()
        }
    }

    pub fn is_identity(&self, tolerance: f64) -> bool {
        self.deviation() < tolerance
    }
}

/// A tile in the consensus network
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConsensusTile {
    pub id: u64,
    pub holonomy: HolonomyMatrix,
    pub neighbors: Vec<u64>, // Laman's theorem establishes edge count (E=2V-3) but places no upper bound on vertex degree
    pub cycle_id: Option<u64>,
}

/// Result of consensus check
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConsensusResult {
    /// True if the tile network has zero holonomy (globally consistent)
    pub is_consistent: bool,
    /// Holonomy deviation (0 = perfect consistency)
    pub deviation: f64,
    /// If inconsistent: ID of faulty tile
    pub faulty_tile: Option<u64>,
    /// Information content: I = -log|Hol(γ)|
    pub information: f64,
}

/// Zero-holonomy checker.
pub struct HolonomyConsensus {
    /// O(1) tile lookup by ID — eliminates O(N) scan
    tile_index: HashMap<u64, usize>,
    tiles: Vec<ConsensusTile>,
    tolerance: f64,
}

impl HolonomyConsensus {
    pub fn new(tolerance: f64) -> Self {
        Self {
            tile_index: HashMap::new(),
            tiles: Vec::new(),
            tolerance,
        }
    }

    /// Add a tile. A tile with an id already present replaces it.
    pub fn add_tile(&mut self, tile: ConsensusTile) {
        match self.tile_index.get(&tile.id) {
            Some(&i) => self.tiles[i] = tile,
            None => {
                self.tile_index.insert(tile.id, self.tiles.len());
                self.tiles.push(tile);
            }
        }
    }

    /// O(1) tile lookup — replaces O(N) iter().find()
    fn get_tile(&self, id: u64) -> Option<&ConsensusTile> {
        self.tile_index.get(&id).and_then(|&i| self.tiles.get(i))
    }

    /// Compute holonomy around a cycle of tiles
    /// O(L) — L = cycle length, not O(N)
    pub fn compute_cycle_holonomy(&self, cycle: &[u64]) -> HolonomyMatrix {
        let mut product = HolonomyMatrix::identity();

        for &tile_id in cycle {
            if let Some(tile) = self.get_tile(tile_id) {
                product = product.multiply(&tile.holonomy);
            }
        }

        product
    }

    /// Check the tile network.
    ///
    /// `is_consistent` means every cycle of a cycle basis multiplies to the
    /// identity within the tolerance. In particular, if one tile is not the
    /// identity (by more than the tolerance), all others are, and it lies on a
    /// cycle, it is found and named.
    ///
    /// What it does not see: tiles on no cycle (so a chain, a tree or an empty
    /// network is always consistent), and errors that cancel each other. The
    /// matrices do not commute in general, so a basis does not speak for every
    /// possible cycle.
    pub fn check_consensus(&self) -> ConsensusResult {
        let cycles = self.find_all_cycles();

        let mut max_deviation = 0.0f64;
        let mut faulty_tile = None;

        for cycle in cycles {
            let holonomy = self.compute_cycle_holonomy(&cycle);
            let deviation = holonomy.deviation();

            if deviation > max_deviation {
                max_deviation = deviation;
                if deviation > self.tolerance {
                    // Find the faulty tile by bisection — O(log L) per cycle
                    faulty_tile = self.locate_fault(cycle, holonomy);
                }
            }
        }

        ConsensusResult {
            is_consistent: max_deviation < self.tolerance,
            deviation: max_deviation,
            faulty_tile,
            information: if max_deviation > 0.0 {
                -(max_deviation.ln())
            } else {
                f64::INFINITY // Perfect consistency = infinite information
            },
        }
    }

    /// A cycle basis of the tile network.
    fn find_all_cycles(&self) -> Vec<Vec<u64>> {
        let ids: Vec<u64> = self.tiles.iter().map(|t| t.id).collect();
        fundamental_cycles(&ids, |i| &self.tiles[i].neighbors)
    }

    /// Locate a faulty tile by cycle bisection. The answer is only meaningful
    /// when a single tile in the cycle is off.
    fn locate_fault(&self, cycle: Vec<u64>, _bad_holonomy: HolonomyMatrix) -> Option<u64> {
        let mut left = 0usize;
        let mut right = cycle.len();

        while right - left > 1 {
            let mid = (left + right) / 2;

            let left_hol = self.compute_cycle_holonomy(&cycle[left..mid]);

            if left_hol.deviation() > self.tolerance {
                right = mid;
            } else {
                left = mid;
            }
        }

        Some(cycle[left])
    }
}
