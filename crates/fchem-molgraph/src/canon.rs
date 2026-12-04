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
//! target-cell choice depend only on graph structure, never on input order, so the tree of an isomorphic input is the image of this one and the least
//! certificate is the same (CG3-01). Equal certificates mean isomorphic graphs because the
//! certificate is the whole graph (CG3-02). Ties left by refinement are explored, never
//! broken by input order (PD-27). Subtrees are skipped only when a discovered automorphism
//! (two leaves with equal certificates, stereo included) maps an explored sibling onto them,
//! and only automorphisms that fix the current prefix pointwise are used.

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
const MAX_STORED_AUTOMORPHISMS: usize = 256;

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
    automorphisms: Vec<Automorphism>,
    free_partitions: Vec<Partition>,
    free_members: Vec<Vec<u32>>,
    uf_parent: Vec<u32>,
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
    if prepared.root.cells == prepared.g.n {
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
    run_with_refiner(g, root, refiner, settings)
}

fn run_prepared<'a>(g: &'a ColoredGraph, root: Partition, settings: &'a Settings) -> Search<'a> {
    run_with_refiner(g, root, Refiner::new(g.n), settings)
}

fn run_with_refiner<'a>(
    g: &'a ColoredGraph,
    root: Partition,
    refiner: Refiner,
    settings: &'a Settings,
) -> Search<'a> {
    let cert_cap = 8 + g.n * 7 + g.bonds.len() * 10;
    let mut search = Search {
        g,
        settings,
        refiner,
        first: None,
        best: None,
        automorphisms: Vec::new(),
        free_partitions: Vec::new(),
        free_members: Vec::new(),
        uf_parent: vec![0; g.n],
        scratch_cert: Vec::with_capacity(cert_cap),
        scratch_edges: Vec::with_capacity(g.bonds.len()),
        #[cfg(test)]
        stats: SearchStats::default(),
    };
    let mut prefix = Vec::new();
    search.explore(root, &mut prefix);
    search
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

    /// Explore the subtree under `p`. `Some(level)` asks the caller chain to resume at the
    /// node of that depth: the rest of this subtree is the image of an explored one under a
    /// just-found automorphism.
    fn explore(&mut self, p: Partition, prefix: &mut Vec<u32>) -> Option<usize> {
        if p.cells == self.g.n {
            let res = self.leaf(&p, prefix);
            self.free_partitions.push(p);
            return res;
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
        let mut result = None;
        for &v in &members {
            if !explored.is_empty() && self.pruned(v, &explored, prefix) {
                continue;
            }
            let mut child = self.clone_partition(&p);
            self.refiner.individualize(&mut child, v);
            self.refiner.refine(&mut child, self.g);
            prefix.push(v);
            let jump = self.explore(child, prefix);
            prefix.pop();
            explored.push(v);
            if let Some(level) = jump
                && level < prefix.len()
            {
                result = Some(level);
                break;
            }
        }
        self.free_members.push(explored);
        self.free_members.push(members);
        self.free_partitions.push(p);
        result
    }

    fn pruned(&mut self, v: u32, explored: &[u32], prefix: &[u32]) -> bool {
        if explored.is_empty() || self.automorphisms.is_empty() {
            return false;
        }
        let Some(first_stab) = self
            .automorphisms
            .iter()
            .position(|auto| prefix.iter().all(|&x| auto.perm[x as usize] == x))
        else {
            return false;
        };
        for (i, slot) in self.uf_parent.iter_mut().enumerate() {
            *slot = i as u32;
        }
        fn find(parent: &mut [u32], mut x: u32) -> u32 {
            while parent[x as usize] != x {
                let next = parent[parent[x as usize] as usize];
                parent[x as usize] = next;
                x = next;
            }
            x
        }
        for auto in &self.automorphisms[first_stab..] {
            if !prefix.iter().all(|&x| auto.perm[x as usize] == x) {
                continue;
            }
            for &x in &auto.moved {
                let y = auto.perm[x as usize];
                let (a, b) = (find(&mut self.uf_parent, x), find(&mut self.uf_parent, y));
                if a != b {
                    self.uf_parent[a.max(b) as usize] = a.min(b);
                }
            }
        }
        let root = find(&mut self.uf_parent, v);
        explored
            .iter()
            .any(|&u| find(&mut self.uf_parent, u) == root)
    }

    fn record_automorphism(&mut self, from: &[u32], to: &[u32]) {
        if self.automorphisms.len() < MAX_STORED_AUTOMORPHISMS {
            let mut perm = vec![0u32; self.g.n];
            for (i, &x) in from.iter().enumerate() {
                perm[x as usize] = to[i];
            }
            let moved: Vec<u32> = (0..self.g.n as u32)
                .filter(|&x| perm[x as usize] != x)
                .collect();
            self.automorphisms.push(Automorphism { perm, moved });
        }
    }

    fn leaf(&mut self, p: &Partition, prefix: &[u32]) -> Option<usize> {
        let vertex_end = 4 + self.g.n * 7;
        write_vertex_certificate(
            self.g,
            self.settings,
            &p.lab,
            &p.pos,
            &mut self.scratch_cert,
        );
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
}
