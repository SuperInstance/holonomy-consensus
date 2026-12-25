//! Counting independent cycles (H1 of a graph)
//!
//! For a graph with V vertices, E edges and C connected components:
//! - H0 = C
//! - H1 = E - V + C, the number of independent cycles
//!
//! `emergence_detected` is true when H1 > 0, that is, when the graph has a
//! cycle. It says nothing about what the agents are doing.

use serde::{Deserialize, Serialize};

/// Result of emergence detection via cohomology
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EmergenceResult {
    /// H0 dimension: number of connected components
    pub h0: usize,
    /// H1 dimension: number of independent cycles (emergent patterns)
    pub h1: usize,
    /// True if emergence detected (H1 > 0)
    pub emergence_detected: bool,
    /// Number of edges in the complex
    pub n_edges: usize,
    /// Number of vertices in the complex
    pub n_vertices: usize,
}

/// Counts the independent cycles of a graph.
pub struct EmergenceDetector;

impl EmergenceDetector {
    /// Compute cohomology groups and detect emergence
    ///
    /// # Arguments
    ///
    /// * `n_vertices` - Number of vertices (agents) in the complex
    /// * `n_edges` - Number of edges (connections) in the complex
    /// * `n_components` - Number of connected components
    ///
    /// # Example
    ///
    /// ```rust
    /// use holonomy_consensus::cohomology::EmergenceDetector;
    ///
    /// // 1024 agents, 12000 connections, 1 component
    /// let result = EmergenceDetector::detect(1024, 12000, 1);
    ///
    /// if result.emergence_detected {
    ///     println!("Emergent pattern detected: {} independent cycles", result.h1);
    /// }
    /// ```
    pub fn detect(n_vertices: usize, n_edges: usize, n_components: usize) -> EmergenceResult {
        let h0 = n_components;
        let h1 = n_edges
            .saturating_add(n_components)
            .saturating_sub(n_vertices);

        EmergenceResult {
            h0,
            h1,
            emergence_detected: h1 > 0,
            n_edges,
            n_vertices,
        }
    }

    /// Compute H1 from an edge list. An edge end that is not in `vertices` is
    /// counted as a vertex; a vertex listed twice counts once. A repeated edge
    /// or a self-loop counts as a cycle.
    pub fn from_edge_list(vertices: &[u64], edges: &[(u64, u64)]) -> EmergenceResult {
        let mut all = vertices.to_vec();
        all.extend(edges.iter().flat_map(|&(a, b)| [a, b]));
        all.sort_unstable();
        all.dedup();

        // Count components via BFS/DFS
        let n_components = Self::count_components(&all, edges);

        Self::detect(all.len(), edges.len(), n_components)
    }

    fn count_components(vertices: &[u64], edges: &[(u64, u64)]) -> usize {
        if vertices.is_empty() {
            return 0;
        }

        let mut adj: std::collections::HashMap<u64, Vec<u64>> = std::collections::HashMap::new();
        for v in vertices {
            adj.entry(*v).or_default();
        }
        for (a, b) in edges {
            adj.entry(*a).or_default().push(*b);
            adj.entry(*b).or_default().push(*a);
        }

        let mut visited = std::collections::HashSet::new();
        let mut components = 0;

        for v in vertices {
            if !visited.contains(v) {
                Self::bfs(*v, &adj, &mut visited);
                components += 1;
            }
        }

        components
    }

    fn bfs(
        start: u64,
        adj: &std::collections::HashMap<u64, Vec<u64>>,
        visited: &mut std::collections::HashSet<u64>,
    ) {
        let mut queue = vec![start];

        while let Some(v) = queue.pop() {
            if visited.contains(&v) {
                continue;
            }
            visited.insert(v);

            if let Some(neighbors) = adj.get(&v) {
                for &n in neighbors {
                    if !visited.contains(&n) {
                        queue.push(n);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flok_formation() {
        // Simulate boid flocking: 100 agents, each connects to ~6 neighbors
        // After flock forms, there should be NO independent cycles (all agents connected)
        // But BEFORE flock forms, H1 > 0 (agents still forming)

        let result = EmergenceDetector::detect(100, 500, 1);
        // 500 - 100 + 1 = 401 independent cycles
        assert_eq!(result.h1, 401);
        assert!(result.emergence_detected);
    }

    #[test]
    fn test_rigid_fleet() {
        // A rigid fleet with exactly 12 neighbors per agent (Laman's theorem)
        // V=1024, E = 12V/2 = 6144, 1 component
        // H1 = 6144 - 1024 + 1 = 5121
        // But wait — for rigidity we need E = 2V - 3 = 2045
        let result = EmergenceDetector::detect(1024, 2045, 1);
        assert_eq!(result.h1, 1022); // H1 > 0 means emergence possible
    }
}
