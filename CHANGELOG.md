# Changelog

## 0.3.0

Several results change, because the old ones were wrong.

### Fixed

- Both engines missed cycles. In small random graphs, one rotated tile on a
  cycle was reported consistent in 1074 of 6614 cases (GL(9): 108 of 2189).
  They now check a cycle basis.
- A NaN matrix was reported consistent.
- `ConstraintResult::check` passed NaN, and passed values just over the bound.
- `EmergenceDetector` returned H1 = 0 whenever edges were fewer than vertices,
  and miscounted edge lists with unlisted or repeated vertices.
- `Vector48` had only 44 different directions; indices 20 to 23 were repeats.
  They are now the four (20, 21, 29) points.
- `from_rotation` did not give a rotation for an axis of length other than 1.
- `pearson_correlation` used unpaired values when the slices differed in length.
- The README example did not compile.

### Changed

- `ConsensusTile` and `HolonomyMatrix` are also exported at the crate root.
- Adding a tile or agent with an existing id replaces it.
- Documentation no longer claims Byzantine fault tolerance, latency figures or
  convergence rates.
