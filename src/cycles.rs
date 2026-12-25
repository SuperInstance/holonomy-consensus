//! A cycle basis of the neighbor graph, shared by both engines.

use std::collections::{BTreeSet, HashMap, VecDeque};

/// The fundamental cycles of a breadth-first spanning forest, each as vertex
/// ids in order around the cycle.
///
/// An edge exists if either end names the other. Unknown ids, self-loops and
/// repeats are ignored. Every vertex that lies on any cycle of the graph lies
/// on at least one of these.
pub(crate) fn fundamental_cycles<'a>(
    ids: &[u64],
    neighbors: impl Fn(usize) -> &'a [u64],
) -> Vec<Vec<u64>> {
    let index: HashMap<u64, usize> = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    let mut adjacent = vec![BTreeSet::new(); ids.len()];
    for a in 0..ids.len() {
        for id in neighbors(a) {
            match index.get(id) {
                Some(&b) if b != a => {
                    adjacent[a].insert(b);
                    adjacent[b].insert(a);
                }
                _ => {}
            }
        }
    }

    // (parent, depth); a root is its own parent.
    let mut tree: Vec<Option<(usize, usize)>> = vec![None; ids.len()];
    for root in 0..ids.len() {
        if tree[root].is_some() {
            continue;
        }
        tree[root] = Some((root, 0));
        let mut queue = VecDeque::from([(root, 0)]);
        while let Some((v, depth)) = queue.pop_front() {
            for &w in &adjacent[v] {
                if tree[w].is_none() {
                    tree[w] = Some((v, depth + 1));
                    queue.push_back((w, depth + 1));
                }
            }
        }
    }
    let tree: Vec<(usize, usize)> = tree.into_iter().flatten().collect();

    let mut cycles = Vec::new();
    for a in 0..ids.len() {
        for &b in adjacent[a].range(a + 1..) {
            if tree[a].0 == b || tree[b].0 == a {
                continue;
            }
            // Climb from both ends to the common ancestor.
            let (mut x, mut y) = (a, b);
            let (mut up, mut down) = (Vec::new(), Vec::new());
            while x != y {
                if tree[x].1 >= tree[y].1 {
                    up.push(ids[x]);
                    x = tree[x].0;
                } else {
                    down.push(ids[y]);
                    y = tree[y].0;
                }
            }
            up.push(ids[x]);
            up.extend(down.into_iter().rev());
            cycles.push(up);
        }
    }
    cycles
}
