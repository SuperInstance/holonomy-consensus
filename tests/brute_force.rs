//! What the checks promise, tried on many small random graphs.

use holonomy_consensus::cohomology::EmergenceDetector;
use holonomy_consensus::consensus::{ConsensusTile, HolonomyConsensus, HolonomyMatrix};
use holonomy_consensus::constraints::{ConstraintResult, HolonomyBounds};
use holonomy_consensus::encoding::Vector48;
use holonomy_consensus::zhc_gl9::{
    pearson_correlation, GL9Agent, GL9HolonomyConsensus, GL9Matrix, IntentVector,
};
use std::collections::HashSet;

fn rng(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn random_graph(s: &mut u64) -> (u64, Vec<(u64, u64)>) {
    let n = 1 + rng(s) % 8;
    let mut edges = Vec::new();
    for a in 0..n {
        for b in a + 1..n {
            if rng(s) % 100 < 40 {
                edges.push((a, b));
            }
        }
    }
    (n, edges)
}

fn components(vertices: &HashSet<u64>, edges: &[(u64, u64)]) -> usize {
    let mut groups: Vec<HashSet<u64>> = vertices.iter().map(|&v| HashSet::from([v])).collect();
    for &(a, b) in edges {
        let i = groups.iter().position(|g| g.contains(&a)).unwrap();
        let j = groups.iter().position(|g| g.contains(&b)).unwrap();
        if i != j {
            let other = groups[j].clone();
            groups[i].extend(other);
            groups.remove(j);
        }
    }
    groups.len()
}

/// On a cycle: some neighbor is still reachable without the edge to it.
fn on_a_cycle(v: u64, n: u64, edges: &[(u64, u64)]) -> bool {
    let all: HashSet<u64> = (0..n).collect();
    edges
        .iter()
        .filter(|&&(a, b)| a == v || b == v)
        .any(|&gone| {
            let rest: Vec<_> = edges.iter().copied().filter(|&e| e != gone).collect();
            components(&all, &rest) == components(&all, edges)
        })
}

fn neighbors(v: u64, edges: &[(u64, u64)]) -> Vec<u64> {
    edges
        .iter()
        .filter_map(|&(a, b)| match v {
            _ if v == a => Some(b),
            _ if v == b => Some(a),
            _ => None,
        })
        .collect()
}

#[test]
fn one_bad_tile_on_a_cycle_is_found() {
    let mut s = 1;
    let (mut missed, mut wrong, mut tried) = (0, 0, 0);
    for _ in 0..3000 {
        let (n, edges) = random_graph(&mut s);
        for bad in (0..n).filter(|&v| on_a_cycle(v, n, &edges)) {
            let mut c = HolonomyConsensus::new(0.01);
            for id in 0..n {
                let angle = if id == bad { 0.5 } else { 0.0 };
                c.add_tile(ConsensusTile {
                    id,
                    holonomy: HolonomyMatrix::from_rotation([0.0, 0.0, 1.0], angle),
                    neighbors: neighbors(id, &edges),
                    cycle_id: None,
                });
            }
            let r = c.check_consensus();
            tried += 1;
            if r.is_consistent {
                missed += 1;
            } else if r.faulty_tile != Some(bad) {
                wrong += 1;
            }
        }
    }
    assert_eq!((missed, wrong), (0, 0), "out of {tried}");
}

fn gl9(n: u64, transform: impl Fn(u64) -> GL9Matrix, edges: &[(u64, u64)]) -> GL9HolonomyConsensus {
    let mut c = GL9HolonomyConsensus::new(0.5);
    for id in 0..n {
        c.add_agent(GL9Agent {
            id,
            transform: transform(id),
            intent: IntentVector::unit(0),
            neighbors: neighbors(id, edges),
        });
    }
    c
}

#[test]
fn one_bad_agent_on_a_cycle_is_found() {
    let mut s = 1;
    let (mut missed, mut wrong, mut tried) = (0, 0, 0);
    for _ in 0..1000 {
        let (n, edges) = random_graph(&mut s);
        for bad in (0..n).filter(|&v| on_a_cycle(v, n, &edges)) {
            let turn = |id| GL9Matrix::plane_rotation(0, 1, if id == bad { 1.0 } else { 0.0 });
            let r = gl9(n, turn, &edges).check_consensus();
            tried += 1;
            if r.is_consistent {
                missed += 1;
            } else if r.faulty_agent != Some(bad) {
                wrong += 1;
            }
        }
    }
    assert_eq!((missed, wrong), (0, 0), "out of {tried}");
}

#[test]
fn nan_is_not_consistent() {
    let mut c = HolonomyConsensus::new(0.01);
    let edges = [(0, 1), (1, 2), (0, 2)];
    for id in 0..3 {
        let mut holonomy = HolonomyMatrix::identity();
        if id == 1 {
            holonomy.0[0][0] = f64::NAN;
        }
        c.add_tile(ConsensusTile {
            id,
            holonomy,
            neighbors: neighbors(id, &edges),
            cycle_id: None,
        });
    }
    assert!(!c.check_consensus().is_consistent);

    let spoiled = |id| {
        let mut m = GL9Matrix::identity();
        if id == 1 {
            m.set(0, 0, f64::NAN);
        }
        m
    };
    assert!(!gl9(3, spoiled, &edges).check_consensus().is_consistent);
}

#[test]
fn the_constraint_bound_is_a_bound() {
    let bounds = HolonomyBounds::default(); // 10 thousandths
    assert!(ConstraintResult::check(0.010, &bounds).pass);
    assert!(!ConstraintResult::check(0.0109, &bounds).pass);
    assert!(!ConstraintResult::check(f64::NAN, &bounds).pass);
    assert!(!ConstraintResult::check(f64::INFINITY, &bounds).pass);
}

#[test]
fn h1_counts_independent_cycles() {
    let mut s = 1;
    for _ in 0..3000 {
        let (n, edges) = random_graph(&mut s);
        let vertices: Vec<u64> = (0..n).collect();
        let c = components(&vertices.iter().copied().collect(), &edges);
        let r = EmergenceDetector::from_edge_list(&vertices, &edges);
        assert_eq!(
            (r.h0, r.h1),
            (c, edges.len() + c - n as usize),
            "{n} {edges:?}"
        );
    }
}

#[test]
fn edge_list_with_unlisted_or_repeated_vertices() {
    let r = EmergenceDetector::from_edge_list(&[1], &[(1, 2), (2, 3), (3, 1)]);
    assert_eq!((r.n_vertices, r.h0, r.h1), (3, 1, 1));
    let r = EmergenceDetector::from_edge_list(&[1, 1, 2], &[(1, 2)]);
    assert_eq!((r.n_vertices, r.h0, r.h1), (2, 1, 0));
}

#[test]
fn the_48_directions_are_48_different_unit_vectors() {
    let mut seen = HashSet::new();
    for (xn, xd, yn, yd) in Vector48::all_directions() {
        assert_eq!(xd, yd);
        let (x, y, d) = (i32::from(xn), i32::from(yn), i32::from(xd));
        assert_eq!(x * x + y * y, d * d);
        seen.insert((xn, xd, yn));
    }
    assert_eq!(seen.len(), 48);
}

#[test]
fn a_rotation_about_a_long_axis_is_still_a_rotation() {
    let m = HolonomyMatrix::from_rotation([0.0, 0.0, 5.0], 0.3);
    let unit = HolonomyMatrix::from_rotation([0.0, 0.0, 1.0], 0.3);
    for (a, b) in m.0.iter().flatten().zip(unit.0.iter().flatten()) {
        assert!((a - b).abs() < 1e-12, "{m:?}");
    }
}

#[test]
fn correlation_uses_only_paired_values() {
    let r = pearson_correlation(&[1.0, 2.0, 3.0, 100.0], &[1.0, 2.0, 3.0]);
    assert!((r - 1.0).abs() < 1e-12, "{r}");
}
