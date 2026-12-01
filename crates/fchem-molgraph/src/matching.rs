//! Maximum matching in general graphs (Edmonds' blossom algorithm), iterative.
//!
//! Used by the aromaticity model to find a Kekulé assignment and to decide which bonds lie
//! in some but not all perfect matchings. Odd cycles (fused five-membered rings, azulene)
//! need the general algorithm; bipartite matching would be wrong there.

use std::collections::VecDeque;

pub(crate) const NONE: usize = usize::MAX;

/// Adjacency lists over `0..n`; vertices outside the matching problem simply have none.
pub(crate) struct Matcher<'a> {
    adj: &'a [Vec<usize>],
}

impl<'a> Matcher<'a> {
    pub(crate) fn new(adj: &'a [Vec<usize>]) -> Self {
        Self { adj }
    }

    /// A maximum matching: greedy start, then one augmenting search per unmatched vertex.
    pub(crate) fn maximum(&self, participants: &[bool]) -> Vec<usize> {
        let n = self.adj.len();
        let mut mate = vec![NONE; n];
        for v in 0..n {
            if !participants[v] || mate[v] != NONE {
                continue;
            }
            if let Some(&w) = self.adj[v]
                .iter()
                .find(|&&w| participants[w] && mate[w] == NONE && w != v)
            {
                mate[v] = w;
                mate[w] = v;
            }
        }
        let blocked = vec![false; n];
        for root in 0..n {
            if participants[root] && mate[root] == NONE {
                self.augment_from(root, &mut mate, &blocked);
            }
        }
        mate
    }

    /// Search an augmenting path from the unmatched `root`, avoiding `blocked` vertices.
    /// On success the matching is augmented in place and `true` is returned.
    pub(crate) fn augment_from(&self, root: usize, mate: &mut [usize], blocked: &[bool]) -> bool {
        let n = self.adj.len();
        let mut used = vec![false; n];
        let mut parent = vec![NONE; n];
        let mut base: Vec<usize> = (0..n).collect();
        let mut queue = VecDeque::new();
        used[root] = true;
        queue.push_back(root);
        while let Some(v) = queue.pop_front() {
            for &to in &self.adj[v] {
                if blocked[to] || base[v] == base[to] || mate[v] == to {
                    continue;
                }
                if to == root || (mate[to] != NONE && parent[mate[to]] != NONE) {
                    let current = lowest_common_base(v, to, mate, &parent, &base);
                    let mut blossom = vec![false; n];
                    mark_path(v, current, to, mate, &mut parent, &base, &mut blossom);
                    mark_path(to, current, v, mate, &mut parent, &base, &mut blossom);
                    for i in 0..n {
                        if blossom[base[i]] {
                            base[i] = current;
                            if !used[i] {
                                used[i] = true;
                                queue.push_back(i);
                            }
                        }
                    }
                } else if parent[to] == NONE {
                    parent[to] = v;
                    if mate[to] == NONE {
                        let mut v = to;
                        while v != NONE {
                            let pv = parent[v];
                            let ppv = mate[pv];
                            mate[v] = pv;
                            mate[pv] = v;
                            v = ppv;
                        }
                        return true;
                    }
                    let next = mate[to];
                    used[next] = true;
                    queue.push_back(next);
                }
            }
        }
        false
    }
}

fn lowest_common_base(
    mut a: usize,
    mut b: usize,
    mate: &[usize],
    parent: &[usize],
    base: &[usize],
) -> usize {
    let mut seen = vec![false; mate.len()];
    loop {
        a = base[a];
        seen[a] = true;
        if mate[a] == NONE {
            break;
        }
        a = parent[mate[a]];
    }
    loop {
        b = base[b];
        if seen[b] {
            return b;
        }
        b = parent[mate[b]];
    }
}

fn mark_path(
    mut v: usize,
    b: usize,
    mut child: usize,
    mate: &[usize],
    parent: &mut [usize],
    base: &[usize],
    blossom: &mut [bool],
) {
    while base[v] != b {
        blossom[base[v]] = true;
        blossom[base[mate[v]]] = true;
        parent[v] = child;
        child = mate[v];
        v = parent[mate[v]];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adjacency(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
        let mut adj = vec![Vec::new(); n];
        for &(a, b) in edges {
            adj[a].push(b);
            adj[b].push(a);
        }
        adj
    }

    fn size(mate: &[usize]) -> usize {
        mate.iter().filter(|m| **m != NONE).count() / 2
    }

    #[test]
    fn odd_cycle_with_tail_needs_a_blossom() {
        // Pentagon 0-4 with a pendant 5 on vertex 0 and a pendant 6 on vertex 2: perfect
        // matching of size 3 plus one free vertex; greedy alone can get stuck.
        let adj = adjacency(7, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 0), (0, 5), (2, 6)]);
        let mate = Matcher::new(&adj).maximum(&[true; 7]);
        assert_eq!(size(&mate), 3);
        for (v, &m) in mate.iter().enumerate() {
            if m != NONE {
                assert_eq!(mate[m], v);
            }
        }
    }

    #[test]
    fn azulene_skeleton_has_a_perfect_matching() {
        // 5-ring 0-1-2-3-4 fused at 0-4 with 7-ring 4-5-6-7-8-9-0.
        let adj = adjacency(
            10,
            &[
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 4),
                (4, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 8),
                (8, 9),
                (9, 0),
            ],
        );
        assert_eq!(size(&Matcher::new(&adj).maximum(&[true; 10])), 5);
    }
}
