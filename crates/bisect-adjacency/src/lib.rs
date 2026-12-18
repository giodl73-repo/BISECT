//! BISECT adjacency graph values and their binary interchange contract.

use std::collections::HashMap;

mod codec;
pub use codec::{deserialize_adjacency, serialize_adjacency, SerializeError};

/// Result of building an adjacency graph.
#[derive(Debug, Clone)]
pub struct AdjacencyGraph {
    /// adjacency[i] = sorted list of neighbor indices
    pub adjacency: Vec<Vec<usize>>,
    /// vertex_weights[i] = population of tract i (1D, always positive)
    pub vertex_weights: Vec<i64>,
    /// edge_weights[(min(i,j), max(i,j))] = shared boundary length in metres.
    /// Water/point adjacency uses the median of land boundary lengths.
    pub edge_weights: HashMap<(usize, usize), f64>,
    pub n_vertices: usize,
    pub n_edges: usize,

    // ── CompactBisect geometry (B.7) ─────────────────────────────────────────
    /// Land area of each tract in m². Empty if not loaded (old .adj.bin files);
    /// CompactBisect falls back to edge-cut selection when empty.
    pub vertex_areas: Vec<f64>,
    /// External perimeter of each tract in metres: the portion of the tract's
    /// total boundary that is NOT shared with any adjacent tract (state borders,
    /// coastlines, rivers). Computed as total_perimeter - Σ(shared edge weights).
    /// Empty when vertex_areas is empty.
    pub vertex_ext_perimeters: Vec<f64>,
}

impl AdjacencyGraph {
    /// Polsby-Popper score of an arbitrary subset of vertices.
    ///
    /// PP(S) = 4π·A(S) / P(S)²  where:
    ///   A(S) = Σ vertex_areas[v]           (total land area, m²)
    ///   P(S) = Σ vertex_ext_perimeters[v]  (external state/coast boundary)
    ///        + Σ edge_weights[(u,v)] for edges crossing the S boundary
    ///
    /// Returns None if geometry data is not loaded (vertex_areas is empty).
    /// Returns 0.0 if P(S) = 0 (degenerate; should not occur with real TIGER data).
    pub fn subgraph_pp(&self, vertices: &std::collections::HashSet<usize>) -> Option<f64> {
        if self.vertex_areas.is_empty() {
            return None;
        }

        let area: f64 = vertices.iter().map(|&v| self.vertex_areas[v]).sum();

        // External perimeter contribution from each tract's non-shared boundary
        let ext: f64 = vertices
            .iter()
            .map(|&v| self.vertex_ext_perimeters[v])
            .sum();

        // Internal boundary: edges where one endpoint is in S and the other is not
        let boundary: f64 = vertices
            .iter()
            .flat_map(|&v| {
                self.adjacency[v]
                    .iter()
                    .filter(|&&u| !vertices.contains(&u))
                    .map(move |&u| {
                        let key = if v < u { (v, u) } else { (u, v) };
                        self.edge_weights.get(&key).copied().unwrap_or(0.0)
                    })
            })
            .sum();

        let perimeter = ext + boundary;
        if perimeter == 0.0 {
            return Some(0.0);
        }
        Some(4.0 * std::f64::consts::PI * area / (perimeter * perimeter))
    }

    /// Set per-vertex land areas (m²) from TIGER ALAND data.
    /// Must be called after `build_adjacency_graph` if CompactBisect is desired.
    /// Panics if `areas.len() != self.n_vertices`.
    pub fn set_areas(&mut self, areas: Vec<f64>) {
        assert_eq!(
            areas.len(),
            self.n_vertices,
            "set_areas: got {} areas for {} vertices",
            areas.len(),
            self.n_vertices
        );
        self.vertex_areas = areas;
    }

    /// Returns true if geometry data is loaded and subgraph_pp() will return Some.
    pub fn has_geometry(&self) -> bool {
        !self.vertex_areas.is_empty() && !self.vertex_ext_perimeters.is_empty()
    }

    /// Geometric-mean Polsby-Popper of two complementary subsets.
    /// Returns None if geometry data is not loaded.
    pub fn geometric_mean_pp(
        &self,
        left: &std::collections::HashSet<usize>,
        right: &std::collections::HashSet<usize>,
    ) -> Option<f64> {
        let pp_l = self.subgraph_pp(left)?;
        let pp_r = self.subgraph_pp(right)?;
        Some((pp_l * pp_r).sqrt())
    }
}
