//! Canonical labelling by individualization and refinement (BD-036.05).
//!
//! The canonical form is the least leaf certificate over the whole search tree. The
//! certificate is a complete description of the graph relabelled by the leaf: vertex
//! attributes, bonds with orders, and the stereo descriptors expressed relative to the
//! leaf order. The initial cells are vertex attributes plus each vertex's distance profile
//! (an isomorphism invariant, see `initial_classes`), so cells stay unions of orbits while
//! vertices that colour refinement alone ties across orbits, such as those of three- and
//! six-membered rings in separate components, start apart; otherwise the search would visit
//! every interleaving of the two (C(16, 8) leaf classes for eight of each). Refinement and
//! target-cell choice depend only on graph structure, never on input order, so the tree
//! of an isomorphic input is the image of this one and the least
//! certificate is the same (CG3-01). Equal certificates mean isomorphic graphs because the
//! certificate is the whole graph (CG3-02). Ties left by refinement are explored, never
//! broken by input order (PD-27). A subtree can be skipped if its vertex header must be
//! strictly greater than the incumbent's, or if a discovered automorphism (equal leaf
//! certificates, stereo included) maps an explored sibling onto it. Only automorphisms
//! that fix the current prefix pointwise are used for sibling orbits.

use crate::graph::{Chirality, DoubleBondConfig, Ligand, sort_parity_is_odd};
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::VecDeque;

thread_local! {
    static ENTRIES: Cell<u64> = const { Cell::new(0) };
}

/// Number of canonicalization runs started on this thread. Test instrumentation for the
/// size-cap check ("the hash routine was never entered"); it carries no identity meaning.
#[doc(hidden)]
pub fn canonicalization_entries() -> u64 {
    ENTRIES.with(Cell::get)
}

/// Bond-code weights for neighbour counting; 25 bits per order, so no carry below 2^25
/// neighbours in one cell.
const WEIGHT: [u128; 6] = [0, 1, 1 << 25, 1 << 50, 1 << 75, 1 << 100];
#[cfg(test)]
const LEGACY_AUTOMORPHISM_LIMIT: usize = 256;

/// The graph as canonicalization sees it, using packed CSR adjacency for fast traversal.
pub(crate) struct ColoredGraph {
    pub(crate) n: usize,
    /// kind, Z, isotope (u16 LE), charge, hydrogens.
    pub(crate) attrs: Vec<[u8; 6]>,
    adj_head: Vec<u32>,
    adj_edges: Vec<(u32, u8)>,
    pub(crate) bonds: Vec<(u32, u32, u8)>,
    /// Initial cell rank per vertex (`initial_classes` with the distance profile).
    pub(crate) class: Vec<u32>,
}

impl ColoredGraph {
    pub(crate) fn new(attrs: Vec<[u8; 6]>, bonds: Vec<(u32, u32, u8)>) -> Self {
        Self::with_profile(attrs, bonds, true)
    }

    fn with_profile(attrs: Vec<[u8; 6]>, bonds: Vec<(u32, u32, u8)>, profile: bool) -> Self {
        let n = attrs.len();
        let mut adj_head = vec![0u32; n + 1];
        for &(a, b, _) in &bonds {
            adj_head[a as usize + 1] += 1;
            adj_head[b as usize + 1] += 1;
        }
        for i in 1..=n {
            adj_head[i] += adj_head[i - 1];
        }
        let mut write = adj_head[..n].to_vec();
        let mut adj_edges = vec![(0u32, 0u8); adj_head[n] as usize];
        for &(a, b, code) in &bonds {
            let pa = write[a as usize] as usize;
            adj_edges[pa] = (b, code);
            write[a as usize] += 1;
            let pb = write[b as usize] as usize;
            adj_edges[pb] = (a, code);
            write[b as usize] += 1;
        }
        let class = initial_classes(&attrs, &adj_head, &adj_edges, profile);
        Self {
            n,
            attrs,
            adj_head,
            adj_edges,
            bonds,
            class,
        }
    }

    #[inline]
    fn neighbors(&self, u: usize) -> &[(u32, u8)] {
        &self.adj_edges[self.adj_head[u] as usize..self.adj_head[u + 1] as usize]
    }
}

/// Dense rank of each vertex's attributes and, with `profile`, its distance profile: the
/// number of vertices unreachable from it, then the number at each BFS distance 1, 2, ...
/// Both are isomorphism invariants, so equal ranks never separate an orbit and the canonical
/// form stays independent of input order; the profile only starts apart vertices that colour
/// refinement would leave tied. O(n (n + m)), once per graph.
fn initial_classes(
    attrs: &[[u8; 6]],
    adj_head: &[u32],
    adj_edges: &[(u32, u8)],
    profile: bool,
) -> Vec<u32> {
    let n = attrs.len();
    let mut seen = vec![0u32; n];
    let mut dist = vec![0u32; n];
    let mut queue = Vec::with_capacity(n);
    let mut counts_buf = Vec::with_capacity(n * if profile { 8 } else { 1 });
    let mut spans = Vec::with_capacity(n);
    for v in 0..n {
        let start = counts_buf.len();
        counts_buf.push(0);
        if profile {
            let epoch = (v + 1) as u32;
            seen[v] = epoch;
            dist[v] = 0;
            queue.clear();
            queue.push(v as u32);
            let mut head = 0usize;
            let mut reached = 1usize;
            while head < queue.len() {
                let x = queue[head] as usize;
                head += 1;
                let nd = dist[x] + 1;
                let edges = &adj_edges[adj_head[x] as usize..adj_head[x + 1] as usize];
                for &(y, _) in edges {
                    let yi = y as usize;
                    if seen[yi] != epoch {
                        seen[yi] = epoch;
                        dist[yi] = nd;
                        let target = start + nd as usize;
                        if counts_buf.len() <= target {
                            counts_buf.resize(target + 1, 0);
                        }
                        counts_buf[target] += 1;
                        reached += 1;
                        queue.push(y);
                    }
                }
            }
            counts_buf[start] = (n - reached) as u32;
        }
        spans.push((start, counts_buf.len()));
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by(|&a, &b| {
        let (sa, ea) = spans[a];
        let (sb, eb) = spans[b];
        attrs[a]
            .cmp(&attrs[b])
            .then_with(|| counts_buf[sa..ea].cmp(&counts_buf[sb..eb]))
    });
    let mut class = vec![0u32; n];
    let mut rank = 0u32;
    for (i, &v) in order.iter().enumerate() {
        if i > 0 {
            let prev = order[i - 1];
            let (sv, ev) = spans[v];
            let (sp, ep) = spans[prev];
            if attrs[v] != attrs[prev] || counts_buf[sv..ev] != counts_buf[sp..ep] {
                rank += 1;
            }
        }
        class[v] = rank;
    }
    class
}

/// A stereo slot's content in one certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Setting {
    /// 0: none or unknown; 1: not stereogenic; 2: unspecified but possible.
    State(u8),
    Tetra {
        ligands: [Ligand; 4],
        chirality: Chirality,
    },
    Double {
        begin_ref: Ligand,
        end_ref: Ligand,
        begin_ligands: [Option<Ligand>; 2],
        end_ligands: [Option<Ligand>; 2],
        config: DoubleBondConfig,
    },
}

pub(crate) const NOT_STEREOGENIC: u8 = 1;
pub(crate) const POSSIBLE: u8 = 2;

/// Per-vertex tetrahedral slots and per-bond double-bond slots.
#[derive(Clone, Debug)]
pub(crate) struct Settings {
    pub(crate) tetra: Vec<Setting>,
    pub(crate) double: Vec<Setting>,
}

impl Settings {
    pub(crate) fn empty(n: usize, m: usize) -> Self {
        Self {
            tetra: vec![Setting::State(0); n],
            double: vec![Setting::State(0); m],
        }
    }
}

pub(crate) struct Canonical {
    pub(crate) certificate: Vec<u8>,
    /// The leaf order that gives `certificate` (position -> vertex).
    pub(crate) lab: Vec<u32>,
}

#[derive(Clone)]
struct Partition {
    lab: Vec<u32>,
    pos: Vec<u32>,
    cell_of: Vec<u32>,
    cell_len: Vec<u32>,
    cells: usize,
}

impl Partition {
    fn copy_from(&mut self, other: &Self) {
        self.lab.copy_from_slice(&other.lab);
        self.pos.copy_from_slice(&other.pos);
        self.cell_of.copy_from_slice(&other.cell_of);
        self.cell_len.copy_from_slice(&other.cell_len);
        self.cells = other.cells;
    }
}

/// Stereo-free equitable partition cached so repeated stereo flip checks share root refinement.
pub(crate) struct Prepared<'a> {
    pub(crate) g: &'a ColoredGraph,
    root: Partition,
}

impl<'a> Prepared<'a> {
    pub(crate) fn cells(&self) -> &[u32] {
        &self.root.cell_of
    }

    /// For paired stereo trials only. Give every vertex outside the trial component a
    /// fixed position in both searches. Those positions depend on the input numbering,
    /// so the resulting certificates must never be used for the molecule's identity.
    pub(crate) fn for_flip(&self, components: &[usize], active: usize) -> Self {
        let mut root = self.root.clone();
        let mut refiner = Refiner::new(self.g.n);
        for (v, &component) in components.iter().enumerate() {
            if component != active && root.cell_len[root.cell_of[v] as usize] > 1 {
                refiner.individualize(&mut root, v as u32);
            }
        }
        refiner.refine(&mut root, self.g);
        Self { g: self.g, root }
    }
}

pub(crate) fn prepare(g: &ColoredGraph) -> Prepared<'_> {
    let mut refiner = Refiner::new(g.n);
    let root = refiner.initial(g);
    Prepared { g, root }
}

struct Refiner {
    key: Vec<u128>,
    touched: Vec<u32>,
    affected: Vec<u32>,
    in_queue: Vec<bool>,
    queue: VecDeque<u32>,
}

impl Refiner {
    fn new(n: usize) -> Self {
        Self {
            key: vec![0; n],
            touched: Vec::new(),
            affected: Vec::new(),
            in_queue: vec![false; n],
            queue: VecDeque::new(),
        }
    }

    fn push(&mut self, start: u32) {
        if !self.in_queue[start as usize] {
            self.in_queue[start as usize] = true;
            self.queue.push_back(start);
        }
    }

    /// The equitable partition of the initial colouring, every cell a splitter.
    fn initial(&mut self, g: &ColoredGraph) -> Partition {
        let n = g.n;
        let mut lab: Vec<u32> = (0..n as u32).collect();
        lab.sort_by_key(|&v| g.class[v as usize]);
        let mut p = Partition {
            pos: vec![0; n],
            cell_of: vec![0; n],
            cell_len: vec![0; n],
            cells: 0,
            lab,
        };
        let mut start = 0usize;
        for i in 1..=n {
            if i == n || g.class[p.lab[i] as usize] != g.class[p.lab[i - 1] as usize] {
                p.cell_len[start] = (i - start) as u32;
                for j in start..i {
                    p.cell_of[p.lab[j] as usize] = start as u32;
                    p.pos[p.lab[j] as usize] = j as u32;
                }
                p.cells += 1;
                self.push(start as u32);
                start = i;
            }
        }
        self.refine(&mut p, g);
        p
    }

    fn refine(&mut self, p: &mut Partition, g: &ColoredGraph) {
        while let Some(w) = self.queue.pop_front() {
            self.in_queue[w as usize] = false;
            if p.cells == g.n {
                while let Some(rem) = self.queue.pop_front() {
                    self.in_queue[rem as usize] = false;
                }
                break;
            }
            let w = w as usize;
            let len = p.cell_len[w] as usize;
            for &u in &p.lab[w..w + len] {
                for &(v, code) in g.neighbors(u as usize) {
                    let v = v as usize;
                    if self.key[v] == 0 {
                        self.touched.push(v as u32);
                    }
                    self.key[v] += WEIGHT[code as usize];
                }
            }
            self.affected.clear();
            for &v in &self.touched {
                self.affected.push(p.cell_of[v as usize]);
            }
            self.affected.sort_unstable();
            self.affected.dedup();
            let affected = std::mem::take(&mut self.affected);
            for &c in &affected {
                if p.cells == g.n {
                    break;
                }
                self.split(p, c as usize);
            }
            self.affected = affected;
            for &v in &self.touched {
                self.key[v as usize] = 0;
            }
            self.touched.clear();
        }
    }

    fn split(&mut self, p: &mut Partition, c: usize) {
        let len = p.cell_len[c] as usize;
        if len <= 1 {
            return;
        }
        let key = &self.key;
        if len == 2 {
            let v0 = p.lab[c];
            let v1 = p.lab[c + 1];
            let (k0, k1) = (key[v0 as usize], key[v1 as usize]);
            if k0 == k1 {
                return;
            }
            if k0 > k1 {
                p.lab.swap(c, c + 1);
                p.pos[p.lab[c] as usize] = c as u32;
                p.pos[p.lab[c + 1] as usize] = (c + 1) as u32;
            }
            p.cell_len[c] = 1;
            p.cell_len[c + 1] = 1;
            p.cell_of[p.lab[c] as usize] = c as u32;
            p.cell_of[p.lab[c + 1] as usize] = (c + 1) as u32;
            p.cells += 1;
            self.push(c as u32);
            self.push((c + 1) as u32);
            return;
        }
        let first = key[p.lab[c] as usize];
        if p.lab[c..c + len].iter().all(|v| key[*v as usize] == first) {
            return;
        }
        p.lab[c..c + len].sort_unstable_by_key(|v| key[*v as usize]);
        for i in c..c + len {
            p.pos[p.lab[i] as usize] = i as u32;
        }
        let mut start = c;
        for i in c + 1..=c + len {
            if i == c + len || self.key[p.lab[i] as usize] != self.key[p.lab[i - 1] as usize] {
                p.cell_len[start] = (i - start) as u32;
                for j in start..i {
                    p.cell_of[p.lab[j] as usize] = start as u32;
                }
                if start != c {
                    p.cells += 1;
                }
                self.push(start as u32);
                start = i;
            }
        }
    }

    fn individualize(&mut self, p: &mut Partition, v: u32) {
        let c = p.cell_of[v as usize] as usize;
        let len = p.cell_len[c] as usize;
        let at = p.pos[v as usize] as usize;
        p.lab.swap(c, at);
        p.pos[p.lab[c] as usize] = c as u32;
        p.pos[p.lab[at] as usize] = at as u32;
        p.cell_len[c] = 1;
        p.cell_len[c + 1] = (len - 1) as u32;
        for j in c + 1..c + len {
            p.cell_of[p.lab[j] as usize] = (c + 1) as u32;
        }
        p.cells += 1;
        self.push(c as u32);
    }
}

/// Cell id per vertex of the equitable refinement of the stereo-free colouring.
#[cfg(test)]
pub(crate) fn equitable_cells(g: &ColoredGraph) -> Vec<u32> {
    prepare(g).root.cell_of
}

struct Leaf {
    lab: Vec<u32>,
    certificate: Vec<u8>,
    path: Vec<u32>,
}

struct Automorphism {
    perm: Vec<u32>,
    moved: Vec<u32>,
}

struct Search<'a> {
    g: &'a ColoredGraph,
    settings: &'a Settings,
    refiner: Refiner,
    first: Option<Leaf>,
    best: Option<Leaf>,
    best_v_bytes: Option<Vec<u8>>,
    v_kind: Vec<u8>,
    has_nonuniform_tetra: bool,
    fast_tetra_states: bool,
    automorphisms: Vec<Automorphism>,
    max_automorphisms: Option<usize>,
    use_vertex_bound: bool,
    #[cfg(test)]
    leaf_budget: Option<usize>,
    #[cfg(test)]
    budget_exhausted: bool,
    free_partitions: Vec<Partition>,
    free_members: Vec<Vec<u32>>,
    uf_parent: Vec<u32>,
    in_prefix: Vec<bool>,
    in_moved: Vec<bool>,
    scratch_cert: Vec<u8>,
    scratch_edges: Vec<u64>,
    #[cfg(test)]
    stats: SearchStats,
}

/// Test instrumentation: leaves visited, and those whose certificate differs from the
/// first leaf's (a leaf not automorphic to it).
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
struct SearchStats {
    leaves: usize,
    unlike_first: usize,
}

/// Canonicalize using a precomputed stereo-free root partition.
pub(crate) fn canonicalize_prepared(prepared: &Prepared<'_>, settings: &Settings) -> Canonical {
    ENTRIES.with(|count| count.set(count.get() + 1));
    // With no edges or stereo, vertices in each cell are interchangeable. Choosing
    // the first member each time leaves the root order unchanged, and every leaf
    // has that same certificate. This avoids one stack frame per isolated atom.
    let isolated = prepared.g.bonds.is_empty()
        && settings
            .tetra
            .iter()
            .all(|s| matches!(s, Setting::State(0)));
    if prepared.root.cells == prepared.g.n || isolated {
        return Canonical {
            certificate: certificate(prepared.g, settings, &prepared.root.lab, &prepared.root.pos),
            lab: prepared.root.lab.clone(),
        };
    }
    match run_prepared(prepared.g, prepared.root.clone(), settings).best {
        Some(best) => Canonical {
            certificate: best.certificate,
            lab: best.lab,
        },
        None => Canonical {
            certificate: certificate(prepared.g, settings, &[], &[]),
            lab: Vec::new(),
        },
    }
}

/// Canonicalize; the result is independent of input vertex order.
#[cfg(test)]
pub(crate) fn canonicalize(g: &ColoredGraph, settings: &Settings) -> Canonical {
    canonicalize_prepared(&prepare(g), settings)
}

/// The whole search; `best` holds the canonical leaf.
#[cfg(test)]
fn run<'a>(g: &'a ColoredGraph, settings: &'a Settings) -> Search<'a> {
    let mut refiner = Refiner::new(g.n);
    let root = refiner.initial(g);
    run_with_options(g, root, refiner, settings, None, true, None)
}

fn run_prepared<'a>(g: &'a ColoredGraph, root: Partition, settings: &'a Settings) -> Search<'a> {
    run_with_options(
        g,
        root,
        Refiner::new(g.n),
        settings,
        None,
        true,
        #[cfg(test)]
        None,
    )
}

fn run_with_options<'a>(
    g: &'a ColoredGraph,
    root: Partition,
    refiner: Refiner,
    settings: &'a Settings,
    max_automorphisms: Option<usize>,
    use_vertex_bound: bool,
    #[cfg(test)] leaf_budget: Option<usize>,
) -> Search<'a> {
    let cert_cap = 8 + g.n * 7 + g.bonds.len() * 10;
    let mut v_kind = vec![0u8; g.n];
    let mut fast_tetra_states = true;
    let mut first_kind: Option<u8> = None;
    let mut has_nonuniform_tetra = false;
    for (v, s) in settings.tetra.iter().enumerate() {
        let k = match *s {
            Setting::State(code) if code <= 2 => code,
            Setting::Tetra { .. } => {
                has_nonuniform_tetra = true;
                3
            }
            Setting::State(_) | Setting::Double { .. } => {
                fast_tetra_states = false;
                0
            }
        };
        v_kind[v] = k;
        match first_kind {
            None => first_kind = Some(k),
            Some(prev) if prev != k => has_nonuniform_tetra = true,
            Some(_) => {}
        }
    }
    let mut search = Search {
        g,
        settings,
        refiner,
        first: None,
        best: None,
        best_v_bytes: None,
        v_kind,
        has_nonuniform_tetra,
        fast_tetra_states,
        automorphisms: Vec::new(),
        max_automorphisms,
        use_vertex_bound,
        #[cfg(test)]
        leaf_budget,
        #[cfg(test)]
        budget_exhausted: false,
        free_partitions: Vec::new(),
        free_members: Vec::new(),
        uf_parent: vec![0; g.n],
        in_prefix: vec![false; g.n],
        in_moved: vec![false; g.n],
        scratch_cert: Vec::with_capacity(cert_cap),
        scratch_edges: Vec::with_capacity(g.bonds.len()),
        #[cfg(test)]
        stats: SearchStats::default(),
    };
    let mut prefix = Vec::new();
    search.explore(root, &mut prefix);
    search
}

fn uf_find(parent: &mut [u32], mut x: u32) -> u32 {
    while parent[x as usize] != x {
        let next = parent[parent[x as usize] as usize];
        parent[x as usize] = next;
        x = next;
    }
    x
}

fn extract_v_bytes(n: usize, cert: &[u8]) -> Vec<u8> {
    (0..n).map(|i| cert[4 + i * 7 + 6]).collect()
}

fn common_prefix(a: &[u32], b: &[u32]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

impl Search<'_> {
    fn clone_partition(&mut self, template: &Partition) -> Partition {
        if let Some(mut recycled) = self.free_partitions.pop() {
            recycled.copy_from(template);
            recycled
        } else {
            template.clone()
        }
    }

    /// Lower bound on the vertex setting byte of `v` in every leaf refining `p`.
    ///
    /// For a tetrahedral center whose four ligands already lie in pairwise distinct cells of
    /// `p`, every discrete refinement preserves the relative order of those ligands, so its
    /// exact setting byte (`3` or `4`) is already determined. Otherwise `3` is a safe minimum.
    #[inline]
    fn vertex_byte_lower_bound(&self, p: &Partition, v: usize) -> u8 {
        let k = self.v_kind[v];
        if k != 3 {
            return k;
        }
        let Setting::Tetra { ligands, chirality } = self.settings.tetra[v] else {
            return k;
        };
        let mut ranks = ligands.map(|l| match l {
            Ligand::ImplicitHydrogen => 0u64,
            Ligand::Vertex(w) => u64::from(p.cell_of[w]) + 1,
        });
        if ranks[0] == ranks[1]
            || ranks[0] == ranks[2]
            || ranks[0] == ranks[3]
            || ranks[1] == ranks[2]
            || ranks[1] == ranks[3]
            || ranks[2] == ranks[3]
        {
            return 3;
        }
        let odd = sort_parity_is_odd(&mut ranks);
        match chirality.flipped_if(odd) {
            Chirality::Anticlockwise => 3,
            Chirality::Clockwise => 4,
        }
    }

    /// Vertex-certificate lower bound over the cells of `p`.
    ///
    /// Because every refinement only permutes vertices inside cells of identical `g.attrs`,
    /// every leaf in `p`'s subtree shares the exact same attribute sequence and differs in
    /// the vertex header only in its per-vertex stereo setting byte. Sorting each cell's
    /// minimum possible setting bytes gives a lexicographical lower bound against
    /// `best`. Any subtree whose lower bound is strictly greater than `best` cannot contain
    /// any leaf `<= best`, so pruning it preserves both `best.certificate` and `best.lab`
    /// while all automorphisms of `best` remain reachable in unpruned subtrees.
    fn prune_by_vertex_cert(&self, p: &Partition) -> bool {
        if !self.use_vertex_bound || !self.has_nonuniform_tetra || !self.fast_tetra_states {
            return false;
        }
        let Some(best_b) = &self.best_v_bytes else {
            return false;
        };
        let mut start = 0usize;
        while start < self.g.n {
            let len = p.cell_len[start] as usize;
            if len == 1 {
                let lo = self.vertex_byte_lower_bound(p, p.lab[start] as usize);
                match lo.cmp(&best_b[start]) {
                    Ordering::Less => return false,
                    Ordering::Greater => return true,
                    Ordering::Equal => {}
                }
            } else {
                let mut counts = [0u32; 5];
                for &v in &p.lab[start..start + len] {
                    counts[self.vertex_byte_lower_bound(p, v as usize) as usize] += 1;
                }
                let mut idx = start;
                for (val, &cnt) in counts.iter().enumerate() {
                    let lo = val as u8;
                    for _ in 0..cnt {
                        match lo.cmp(&best_b[idx]) {
                            Ordering::Less => return false,
                            Ordering::Greater => return true,
                            Ordering::Equal => {}
                        }
                        idx += 1;
                    }
                }
            }
            start += len;
        }
        false
    }

    /// Explore the subtree under `p`. `Some(level)` asks the caller chain to resume at the
    /// node of that depth: the rest of this subtree is the image of an explored one under a
    /// just-found automorphism.
    fn explore(&mut self, p: Partition, prefix: &mut Vec<u32>) -> Option<usize> {
        #[cfg(test)]
        if self.budget_exhausted {
            self.free_partitions.push(p);
            return None;
        }
        if p.cells == self.g.n {
            let res = self.leaf(&p, prefix);
            self.free_partitions.push(p);
            return res;
        }
        if self.prune_by_vertex_cert(&p) {
            self.free_partitions.push(p);
            return None;
        }
        let mut target = 0usize;
        while p.cell_len[target] == 1 {
            target += 1;
        }
        let len = p.cell_len[target] as usize;
        let mut members = self.free_members.pop().unwrap_or_default();
        members.clear();
        members.extend_from_slice(&p.lab[target..target + len]);
        let mut explored = self.free_members.pop().unwrap_or_default();
        explored.clear();
        let mut orbits = self.free_members.pop().unwrap_or_default();
        let mut orbits_init = false;
        let mut autos_seen = 0usize;
        let mut result = None;
        for &v in &members {
            #[cfg(test)]
            if self.budget_exhausted {
                break;
            }
            if !explored.is_empty() && !self.automorphisms.is_empty() {
                if !orbits_init {
                    orbits.clear();
                    orbits.extend(0..self.g.n as u32);
                    orbits_init = true;
                }
                if autos_seen < self.automorphisms.len() {
                    for auto in &self.automorphisms[autos_seen..] {
                        if auto.moved.iter().all(|&x| !self.in_prefix[x as usize]) {
                            for &x in &auto.moved {
                                let y = auto.perm[x as usize];
                                let (a, b) = (uf_find(&mut orbits, x), uf_find(&mut orbits, y));
                                if a != b {
                                    orbits[a.max(b) as usize] = a.min(b);
                                }
                            }
                        }
                    }
                    autos_seen = self.automorphisms.len();
                }
                let root = uf_find(&mut orbits, v);
                if explored.iter().any(|&u| uf_find(&mut orbits, u) == root) {
                    continue;
                }
            }
            let mut child = self.clone_partition(&p);
            self.refiner.individualize(&mut child, v);
            self.refiner.refine(&mut child, self.g);
            prefix.push(v);
            self.in_prefix[v as usize] = true;
            let jump = self.explore(child, prefix);
            self.in_prefix[v as usize] = false;
            prefix.pop();
            explored.push(v);
            if let Some(level) = jump
                && level < prefix.len()
            {
                result = Some(level);
                break;
            }
        }
        self.free_members.push(orbits);
        self.free_members.push(explored);
        self.free_members.push(members);
        self.free_partitions.push(p);
        result
    }

    fn record_automorphism(&mut self, from: &[u32], to: &[u32]) {
        if self
            .max_automorphisms
            .is_some_and(|limit| self.automorphisms.len() >= limit)
        {
            return;
        }
        let mut perm = vec![0u32; self.g.n];
        for (i, &x) in from.iter().enumerate() {
            perm[x as usize] = to[i];
        }
        let moved: Vec<u32> = (0..self.g.n as u32)
            .filter(|&x| perm[x as usize] != x)
            .collect();
        if moved.is_empty() {
            return;
        }
        // Keep only symmetries that join at least two orbits left apart by existing
        // stored symmetries whose support is contained in `moved` (and therefore fix
        // every prefix that `perm` fixes).
        if !self.automorphisms.is_empty() {
            for &x in &moved {
                self.uf_parent[x as usize] = x;
                self.in_moved[x as usize] = true;
            }
            for auto in &self.automorphisms {
                if auto.moved.len() <= moved.len()
                    && auto.moved.iter().all(|&x| self.in_moved[x as usize])
                {
                    for &x in &auto.moved {
                        let y = auto.perm[x as usize];
                        let (a, b) = (
                            uf_find(&mut self.uf_parent, x),
                            uf_find(&mut self.uf_parent, y),
                        );
                        if a != b {
                            self.uf_parent[a.max(b) as usize] = a.min(b);
                        }
                    }
                }
            }
            let merges = moved.iter().any(|&x| {
                uf_find(&mut self.uf_parent, x) != uf_find(&mut self.uf_parent, perm[x as usize])
            });
            for &x in &moved {
                self.in_moved[x as usize] = false;
            }
            if !merges {
                return;
            }
        }
        self.automorphisms.push(Automorphism { perm, moved });
    }

    fn leaf(&mut self, p: &Partition, prefix: &[u32]) -> Option<usize> {
        #[cfg(test)]
        if self
            .leaf_budget
            .is_some_and(|budget| self.stats.leaves >= budget)
        {
            self.budget_exhausted = true;
            return None;
        }
        let vertex_end = 4 + self.g.n * 7;
        write_vertex_certificate(
            self.g,
            self.settings,
            &p.lab,
            &p.pos,
            &mut self.scratch_cert,
        );
        // The first leaf may have lost. A match with it can still supply an
        // automorphism and a backjump, even when its header cannot win.
        let fast_skip = if let (Some(first), Some(best)) = (&self.first, &self.best) {
            let v_bytes = &self.scratch_cert[..vertex_end];
            v_bytes != &first.certificate[..vertex_end]
                && v_bytes.cmp(&best.certificate[..vertex_end]) == Ordering::Greater
        } else {
            false
        };
        if fast_skip {
            #[cfg(test)]
            {
                self.stats.leaves += 1;
                self.stats.unlike_first += 1;
            }
            return None;
        }
        write_edge_certificate(
            self.g,
            self.settings,
            &p.pos,
            &mut self.scratch_edges,
            &mut self.scratch_cert,
        );
        #[cfg(test)]
        {
            self.stats.leaves += 1;
            if self
                .first
                .as_ref()
                .is_some_and(|f| f.certificate != self.scratch_cert)
            {
                self.stats.unlike_first += 1;
            }
        }
        let Some(first) = &self.first else {
            let cert = self.scratch_cert.clone();
            self.best_v_bytes = Some(extract_v_bytes(self.g.n, &cert));
            self.first = Some(Leaf {
                lab: p.lab.clone(),
                certificate: cert.clone(),
                path: prefix.to_vec(),
            });
            self.best = Some(Leaf {
                lab: p.lab.clone(),
                certificate: cert,
                path: prefix.to_vec(),
            });
            return None;
        };
        if self.scratch_cert == first.certificate {
            let (from, level) = (first.lab.clone(), common_prefix(prefix, &first.path));
            self.record_automorphism(&from, &p.lab);
            return Some(level);
        }
        let best = self.best.as_ref().expect("best is set with first");
        if self.scratch_cert == best.certificate {
            let (from, level) = (best.lab.clone(), common_prefix(prefix, &best.path));
            self.record_automorphism(&from, &p.lab);
            return Some(level);
        }
        if self.scratch_cert < best.certificate {
            self.best_v_bytes = Some(extract_v_bytes(self.g.n, &self.scratch_cert));
            self.best = Some(Leaf {
                lab: p.lab.clone(),
                certificate: self.scratch_cert.clone(),
                path: prefix.to_vec(),
            });
        }
        None
    }
}

fn ligand_rank(ligand: Ligand, pos: &[u32]) -> u64 {
    match ligand {
        Ligand::ImplicitHydrogen => 0,
        Ligand::Vertex(v) => u64::from(pos[v]) + 1,
    }
}

pub(crate) fn setting_byte(setting: &Setting, pos: &[u32]) -> u8 {
    match *setting {
        Setting::State(state) => state,
        Setting::Tetra { ligands, chirality } => {
            let mut ranks = ligands.map(|l| ligand_rank(l, pos));
            let odd = sort_parity_is_odd(&mut ranks);
            match chirality.flipped_if(odd) {
                Chirality::Anticlockwise => 3,
                Chirality::Clockwise => 4,
            }
        }
        Setting::Double {
            begin_ref,
            end_ref,
            begin_ligands,
            end_ligands,
            config,
        } => {
            let least = |ligands: [Option<Ligand>; 2]| {
                ligands
                    .iter()
                    .flatten()
                    .map(|l| ligand_rank(*l, pos))
                    .min()
                    .unwrap_or(0)
            };
            let mut config = config;
            if ligand_rank(begin_ref, pos) != least(begin_ligands) {
                config = config.flipped();
            }
            if ligand_rank(end_ref, pos) != least(end_ligands) {
                config = config.flipped();
            }
            match config {
                DoubleBondConfig::Cis => 3,
                DoubleBondConfig::Trans => 4,
            }
        }
    }
}

fn write_vertex_certificate(
    g: &ColoredGraph,
    settings: &Settings,
    lab: &[u32],
    pos: &[u32],
    out: &mut Vec<u8>,
) {
    out.clear();
    out.extend_from_slice(&(g.n as u32).to_le_bytes());
    for &v in lab {
        out.extend_from_slice(&g.attrs[v as usize]);
        out.push(setting_byte(&settings.tetra[v as usize], pos));
    }
}

fn write_edge_certificate(
    g: &ColoredGraph,
    settings: &Settings,
    pos: &[u32],
    edges: &mut Vec<u64>,
    out: &mut Vec<u8>,
) {
    assert!(g.n <= (1 << 24), "vertex count exceeds 24-bit edge packing");
    edges.clear();
    for (i, &(a, b, code)) in g.bonds.iter().enumerate() {
        let (pa, pb) = (pos[a as usize], pos[b as usize]);
        let packed = (u64::from(pa.min(pb)) << 40)
            | (u64::from(pa.max(pb)) << 16)
            | (u64::from(code) << 8)
            | u64::from(setting_byte(&settings.double[i], pos));
        edges.push(packed);
    }
    edges.sort_unstable();
    out.extend_from_slice(&(edges.len() as u32).to_le_bytes());
    for &packed in edges.iter() {
        let a = (packed >> 40) as u32;
        let b = ((packed >> 16) & 0x00ff_ffff) as u32;
        let code = (packed >> 8) as u8;
        let state = packed as u8;
        out.extend_from_slice(&a.to_le_bytes());
        out.extend_from_slice(&b.to_le_bytes());
        out.push(code);
        out.push(state);
    }
}

/// The graph relabelled by `lab` (position -> vertex), with stereo relative to that order.
pub(crate) fn certificate(
    g: &ColoredGraph,
    settings: &Settings,
    lab: &[u32],
    pos: &[u32],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + g.n * 7 + g.bonds.len() * 10);
    let mut edges = Vec::with_capacity(g.bonds.len());
    write_vertex_certificate(g, settings, lab, pos, &mut out);
    write_edge_certificate(g, settings, pos, &mut edges, &mut out);
    out
}

#[cfg(test)]
mod tests {
    //! The search on k three-membered and k six-membered rings in separate components, whose
    //! vertices colour refinement alone cannot tell apart. Green proves that with the
    //! distance-profile classes every cell there is an orbit (no leaf differs from the first)
    //! and the search stays small, and that with colour refinement only (the planted arm)
    //! each interleaving of the two ring kinds is its own leaf class. It does not bound the
    //! search on graphs whose ties the profile also misses (strongly regular graphs, for
    //! example); those stay correct but may be slow.
    use super::*;
    use crate::graph::BondOrder;

    fn rings(k: usize, profile: bool) -> ColoredGraph {
        let single = BondOrder::Single.code();
        let mut n = 0usize;
        let mut bonds = Vec::new();
        for copy in 0..2 * k {
            // Alternate the two kinds, so input order does not group them.
            let size = if copy % 2 == 0 { 3 } else { 6 };
            let base = n;
            n += size;
            for i in 0..size {
                let (a, b) = (base + i, base + (i + 1) % size);
                bonds.push((a as u32, b as u32, single));
            }
        }
        // Every vertex a CH2 carbon.
        let attrs = vec![[0, 6, 0, 0, 0, 2]; n];
        ColoredGraph::with_profile(attrs, bonds, profile)
    }

    fn stats(g: &ColoredGraph) -> SearchStats {
        run(g, &Settings::empty(g.n, g.bonds.len())).stats
    }

    #[test]
    fn distance_profiles_keep_wl_tied_ring_components_to_one_leaf_class() {
        for k in [4, 8] {
            let g = rings(k, true);
            let s = stats(&g);
            assert_eq!(s.unlike_first, 0, "k {k}: {s:?}");
            assert!(s.leaves <= 4 * g.n, "k {k}, n {}: {s:?}", g.n);
        }
    }

    #[test]
    fn planted_colour_refinement_only_mixes_the_ring_kinds() {
        // Vertex 0 is in the first three-membered ring, vertex 3 in the first six-membered.
        for k in [2, 4, 8] {
            let tied = equitable_cells(&rings(k, false));
            let apart = equitable_cells(&rings(k, true));
            assert_eq!(tied[0], tied[3], "k {k}: colour refinement separated them");
            assert_ne!(
                apart[0], apart[3],
                "k {k}: the profile did not separate them"
            );
        }
        // Two of each kind: C(4, 2) = 6 orders of the ring kinds along a leaf, no two
        // automorphic, so at least five leaves differ from the first. (Not four of each: a
        // class whose first leaf is neither the first nor the best finds no automorphism and
        // is searched exhaustively, up to 8! * 6^4 * 12^4, about 1.1e12 leaves.)
        let s = stats(&rings(2, false));
        assert!(s.unlike_first >= 5, "{s:?}");
    }

    fn protons(k: usize) -> ColoredGraph {
        let attrs = vec![[0, 1, 0, 0, 1, 0]; k];
        ColoredGraph::new(attrs, Vec::new())
    }

    #[test]
    fn a_repeat_of_the_first_leaf_can_still_backjump_after_it_loses() {
        let g = protons(4);
        let mut settings = Settings::empty(g.n, 0);
        // Synthetic marks. The first order reads 1010 and the minimum reads 0011.
        for v in [0, 2] {
            settings.tetra[v] = Setting::State(NOT_STEREOGENIC);
        }
        let mut search = run(&g, &settings);
        let first = search.first.as_ref().unwrap();
        assert!(first.certificate > search.best.as_ref().unwrap().certificate);

        // Swap the two unmarked vertices. The path shares only its first choice
        // with the initial path. A strict comparison to the winner misses this.
        let prefix = [0, 3, 2];
        let mut repeat = prepare(&g).root;
        for &v in &prefix {
            search.refiner.individualize(&mut repeat, v);
            search.refiner.refine(&mut repeat, &g);
        }
        assert_eq!(repeat.lab, [0, 3, 2, 1]);
        let unlike = search.stats.unlike_first;
        assert_eq!(search.leaf(&repeat, &prefix), Some(1));
        assert_eq!(search.stats.unlike_first, unlike);
    }

    #[test]
    fn isolated_atoms_keep_the_first_minimum_and_respect_distinct_states() {
        let h = [0, 1, 0, 0, 1, 0];
        let f = [0, 9, 0, 0, 255, 0];
        let mixed = ColoredGraph::new(vec![f, h, f, h, h, f], vec![]);
        for g in [protons(8), mixed] {
            let mut settings = Settings::empty(g.n, 0);
            let prepared = prepare(&g);
            let check = |s: &Settings| {
                let expected = run(&g, s).best.unwrap();
                let actual = canonicalize_prepared(&prepared, s);
                assert_eq!(actual.certificate, expected.certificate);
                assert_eq!(actual.lab, expected.lab);
                actual.lab
            };
            assert_eq!(check(&settings), prepared.root.lab);
            // Plant a difference within the first cell. The first leaf now loses.
            settings.tetra[prepared.root.lab[0] as usize] = Setting::State(POSSIBLE);
            assert_ne!(check(&settings), prepared.root.lab);
        }
    }

    fn neopentanes(k: usize) -> ColoredGraph {
        let single = BondOrder::Single.code();
        let mut attrs = Vec::with_capacity(k * 5);
        let mut bonds = Vec::with_capacity(k * 4);
        for copy in 0..k {
            let center = (copy * 5) as u32;
            attrs.push([0, 6, 0, 0, 0, 0]);
            for j in 1..=4u32 {
                attrs.push([0, 6, 0, 0, 0, 3]);
                bonds.push((center, center + j, single));
            }
        }
        ColoredGraph::new(attrs, bonds)
    }

    fn cubanes(k: usize) -> ColoredGraph {
        let single = BondOrder::Single.code();
        let cube_edges = [
            (0, 1),
            (1, 2),
            (2, 3),
            (3, 0),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 4),
            (0, 4),
            (1, 5),
            (2, 6),
            (3, 7),
        ];
        let mut attrs = Vec::with_capacity(k * 8);
        let mut bonds = Vec::with_capacity(k * 12);
        for copy in 0..k {
            let base = (copy * 8) as u32;
            for _ in 0..8 {
                attrs.push([0, 6, 0, 0, 0, 1]);
            }
            for (a, b) in cube_edges {
                bonds.push((base + a, base + b, single));
            }
        }
        ColoredGraph::new(attrs, bonds)
    }

    #[test]
    fn vertex_cert_bound_preserves_exact_canonical_certificate() {
        let neo = neopentanes(4);
        let mut neo_settings = Settings::empty(neo.n, neo.bonds.len());
        neo_settings.tetra[0] = Setting::Tetra {
            ligands: [
                Ligand::Vertex(1),
                Ligand::Vertex(2),
                Ligand::Vertex(3),
                Ligand::Vertex(4),
            ],
            chirality: Chirality::Anticlockwise,
        };
        neo_settings.tetra[5] = Setting::State(NOT_STEREOGENIC);
        let with_bound = run_with_options(
            &neo,
            Refiner::new(neo.n).initial(&neo),
            Refiner::new(neo.n),
            &neo_settings,
            None,
            true,
            None,
        );
        let without_bound = run_with_options(
            &neo,
            Refiner::new(neo.n).initial(&neo),
            Refiner::new(neo.n),
            &neo_settings,
            None,
            false,
            None,
        );
        assert_eq!(
            with_bound.best.as_ref().unwrap().certificate,
            without_bound.best.as_ref().unwrap().certificate
        );
        assert_eq!(
            with_bound.best.as_ref().unwrap().lab,
            without_bound.best.as_ref().unwrap().lab
        );

        let cub = cubanes(3);
        let mut cub_settings = Settings::empty(cub.n, cub.bonds.len());
        cub_settings.tetra[0] = Setting::Tetra {
            ligands: [
                Ligand::Vertex(1),
                Ligand::Vertex(3),
                Ligand::Vertex(4),
                Ligand::ImplicitHydrogen,
            ],
            chirality: Chirality::Clockwise,
        };
        let with_bound = run_with_options(
            &cub,
            Refiner::new(cub.n).initial(&cub),
            Refiner::new(cub.n),
            &cub_settings,
            None,
            true,
            None,
        );
        let without_bound = run_with_options(
            &cub,
            Refiner::new(cub.n).initial(&cub),
            Refiner::new(cub.n),
            &cub_settings,
            None,
            false,
            None,
        );
        assert_eq!(
            with_bound.best.as_ref().unwrap().certificate,
            without_bound.best.as_ref().unwrap().certificate
        );
        assert_eq!(
            with_bound.best.as_ref().unwrap().lab,
            without_bound.best.as_ref().unwrap().lab
        );
    }

    #[test]
    fn planted_legacy_256_automorphism_limit_blows_up() {
        // Honest arm: 400 identical protons need 399 orbit-merging symmetries; with no
        // 256-entry cap the search visits exactly 400 leaves.
        let g = protons(400);
        let empty = Settings::empty(g.n, g.bonds.len());
        let honest = run_with_options(
            &g,
            Refiner::new(g.n).initial(&g),
            Refiner::new(g.n),
            &empty,
            None,
            true,
            Some(5_000),
        );
        assert!(!honest.budget_exhausted, "honest 400 protons blew budget");
        assert_eq!(honest.stats.leaves, 400);
        assert_eq!(honest.automorphisms.len(), 399);

        // Planted defect: restoring the 256-automorphism cap drops the 257th+ symmetries
        // (leaving 143 unmerged protons) and drives the search past the 5,000-leaf budget.
        let planted = run_with_options(
            &g,
            Refiner::new(g.n).initial(&g),
            Refiner::new(g.n),
            &empty,
            Some(LEGACY_AUTOMORPHISM_LIMIT),
            true,
            Some(5_000),
        );
        assert!(
            planted.budget_exhausted,
            "planted 256-cap should exhaust budget on 400 protons, got {} leaves",
            planted.stats.leaves
        );
    }

    #[test]
    fn one_configured_center_preserves_the_winning_label_and_certificate() {
        // Both searches finish on this input. Compare their actual answers, including
        // the first labelling that reaches the minimum, independently of the leaf count.
        let neo = neopentanes(9);
        let mut settings = Settings::empty(neo.n, neo.bonds.len());
        settings.tetra[0] = Setting::Tetra {
            ligands: [
                Ligand::Vertex(1),
                Ligand::Vertex(2),
                Ligand::Vertex(3),
                Ligand::Vertex(4),
            ],
            chirality: Chirality::Anticlockwise,
        };
        let honest_neo = run_with_options(
            &neo,
            Refiner::new(neo.n).initial(&neo),
            Refiner::new(neo.n),
            &settings,
            None,
            true,
            Some(5_000),
        );
        assert!(
            !honest_neo.budget_exhausted && honest_neo.stats.leaves < 500,
            "honest 9 neopentanes: exhausted={}, leaves={}",
            honest_neo.budget_exhausted,
            honest_neo.stats.leaves
        );
        let reference = run_with_options(
            &neo,
            Refiner::new(neo.n).initial(&neo),
            Refiner::new(neo.n),
            &settings,
            None,
            false,
            Some(5_000),
        );
        assert!(!reference.budget_exhausted);
        let winner = honest_neo.best.unwrap();
        let expected = reference.best.unwrap();
        assert_eq!(winner.certificate, expected.certificate);
        assert_eq!(winner.lab, expected.lab);
    }

    #[test]
    fn vertex_bound_prunes_interleavings_of_two_center_states() {
        // Graph refinement ties all sixteen centers. Once the first cell is
        // individualized, the two state bytes distinguish C(16,8) = 12,870
        // possible center sequences. No automorphism preserves the certificate
        // while exchanging two distinct states. Keep the generator policy identical
        // in both arms so only the vertex bound can avoid enumerating those leaves.
        let neo = neopentanes(16);
        let mut settings = Settings::empty(neo.n, neo.bonds.len());
        for copy in 8..16 {
            settings.tetra[5 * copy] = Setting::State(NOT_STEREOGENIC);
        }
        let search = |bound| {
            run_with_options(
                &neo,
                Refiner::new(neo.n).initial(&neo),
                Refiner::new(neo.n),
                &settings,
                None,
                bound,
                Some(5_000),
            )
        };
        let honest = search(true);
        assert!(
            !honest.budget_exhausted && honest.stats.leaves < 500,
            "bounded search visited {} leaves",
            honest.stats.leaves
        );
        let bytes = extract_v_bytes(neo.n, &honest.best.unwrap().certificate);
        assert_eq!(&bytes[..8], &[0; 8]);
        assert_eq!(&bytes[8..16], &[NOT_STEREOGENIC; 8]);
        let unbounded = search(false);
        assert!(unbounded.budget_exhausted);
        assert_eq!(unbounded.stats.leaves, 5_000);
    }
}
