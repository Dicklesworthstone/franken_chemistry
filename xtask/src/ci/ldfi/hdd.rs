//! Hierarchical Delta Debugging (`HddShrinker`; Misherghi & Su 2006, Alien Graveyard §6.15; FW-72.01).
//!
//! Top-down level-by-level `ddmin` over structured JSON/TOML/line-tree documents, strictly bounded
//! by `max_steps <= 256` and emitting the minimal failing core alongside its BLAKE3 predicate hash.

use crate::journey::b3::digest;

/// Default maximum predicate evaluations per HDD shrink run (FW-72.01).
pub const DEFAULT_MAX_SHRINK_STEPS: usize = 256;

/// Generic tree node representing a hierarchical document (JSON object/array, TOML section, lines).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HddNode {
    header: String,
    footer: String,
    children: Vec<HddNode>,
}

impl HddNode {
    /// Leaf line/entry node.
    #[must_use]
    pub fn leaf(line: impl Into<String>) -> Self {
        Self {
            header: line.into(),
            footer: String::new(),
            children: Vec::new(),
        }
    }

    /// Composite node wrapping `children` between `header` and `footer`.
    #[must_use]
    pub fn branch(header: impl Into<String>, footer: impl Into<String>, children: Vec<HddNode>) -> Self {
        Self {
            header: header.into(),
            footer: footer.into(),
            children,
        }
    }

    /// Build a 2-level line tree (e.g. TOML/JSONL/recipe document) splitting into lines.
    #[must_use]
    pub fn from_lines(text: &str) -> Self {
        let children: Vec<HddNode> = text.lines().map(Self::leaf).collect();
        Self::branch("", "", children)
    }

    /// Build a JSON object tree (`{ "k": v, ... }`) where each top-level key-value line is a child.
    #[must_use]
    pub fn from_json_lines(text: &str) -> Self {
        let trimmed: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if trimmed.len() >= 2 && trimmed.first() == Some(&"{") && trimmed.last() == Some(&"}") {
            let children = trimmed[1..trimmed.len() - 1]
                .iter()
                .map(|l| Self::leaf(l.trim_end_matches(',')))
                .collect();
            Self::branch("{", "}", children)
        } else {
            Self::from_lines(text)
        }
    }

    #[must_use]
    pub fn node_count(&self) -> usize {
        if self.children.is_empty() {
            1
        } else {
            self.children.iter().map(Self::node_count).sum()
        }
    }

    #[must_use]
    pub fn render(&self) -> String {
        if self.children.is_empty() {
            return self.header.clone();
        }
        let is_json_obj = self.header == "{" && self.footer == "}";
        let mut out = String::new();
        if !self.header.is_empty() {
            out.push_str(&self.header);
            out.push('\n');
        }
        for (i, ch) in self.children.iter().enumerate() {
            out.push_str(&ch.render());
            if is_json_obj && i + 1 < self.children.len() {
                out.push(',');
            }
            out.push('\n');
        }
        if !self.footer.is_empty() {
            out.push_str(&self.footer);
            out.push('\n');
        }
        out
    }
}

/// Output of [`HddShrinker::shrink`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HddResult {
    shrunk_tree: HddNode,
    shrunk_text: String,
    original_leaves: usize,
    final_leaves: usize,
    steps_used: usize,
    truncated: bool,
    predicate_digest: String,
}

impl HddResult {
    #[must_use] pub fn shrunk_tree(&self) -> &HddNode { &self.shrunk_tree }
    #[must_use] pub fn shrunk_text(&self) -> &str { &self.shrunk_text }
    #[must_use] pub const fn original_leaves(&self) -> usize { self.original_leaves }
    #[must_use] pub const fn final_leaves(&self) -> usize { self.final_leaves }
    #[must_use] pub const fn steps_used(&self) -> usize { self.steps_used }
    #[must_use] pub const fn truncated(&self) -> bool { self.truncated }
    #[must_use] pub fn predicate_digest(&self) -> &str { &self.predicate_digest }
}

/// Bounded top-down Hierarchical Delta Debugging shrinker (`§6.15`).
#[derive(Debug, Clone, Copy)]
pub struct HddShrinker {
    max_steps: usize,
}

impl Default for HddShrinker {
    fn default() -> Self {
        Self {
            max_steps: DEFAULT_MAX_SHRINK_STEPS,
        }
    }
}

impl HddShrinker {
    #[must_use]
    pub fn new(max_steps: usize) -> Self {
        Self {
            max_steps: max_steps.clamp(1, DEFAULT_MAX_SHRINK_STEPS),
        }
    }

    /// Shrink `tree` top-down while `fails(&rendered_text)` remains `true`.
    pub fn shrink<F>(&self, tree: &HddNode, mut fails: F) -> Result<HddResult, String>
    where
        F: FnMut(&str) -> bool,
    {
        let orig_leaves = tree.node_count();
        let initial = tree.render();
        if !fails(&initial) {
            return Err("HDD initial input does not satisfy failure predicate".to_owned());
        }
        let mut current = tree.clone();
        let mut steps = 0usize;
        let mut truncated = false;

        self.ddmin_children(&mut current, &mut fails, &mut steps, &mut truncated);
        let shrunk_text = current.render();
        let predicate_digest = digest(shrunk_text.as_bytes());
        let final_leaves = current.node_count();
        Ok(HddResult {
            shrunk_tree: current,
            shrunk_text,
            original_leaves: orig_leaves,
            final_leaves,
            steps_used: steps,
            truncated,
            predicate_digest,
        })
    }

    fn ddmin_children<F>(
        &self,
        node: &mut HddNode,
        fails: &mut F,
        steps: &mut usize,
        truncated: &mut bool,
    ) where
        F: FnMut(&str) -> bool,
    {
        if node.children.len() <= 1 {
            if let Some(ch) = node.children.first_mut() {
                self.ddmin_children(ch, fails, steps, truncated);
            }
            return;
        }
        let mut gran = 2usize;
        while node.children.len() > 1 {
            if *steps >= self.max_steps {
                *truncated = true;
                return;
            }
            let n = node.children.len();
            let chunk = n.div_ceil(gran);
            let mut reduced = false;

            // 1. Try reducing directly to a single chunk (binary search zoom-in).
            let mut start = 0;
            while start < n {
                if *steps >= self.max_steps {
                    *truncated = true;
                    return;
                }
                let end = (start + chunk).min(n);
                let saved = node.children.clone();
                node.children = saved[start..end].to_vec();
                *steps += 1;
                if fails(&node.render()) {
                    gran = 2;
                    reduced = true;
                    break;
                }
                node.children = saved;
                start = end;
            }
            if reduced {
                continue;
            }

            // 2. Try removing one chunk (complement reduction).
            let mut start = 0;
            while start < n {
                if *steps >= self.max_steps {
                    *truncated = true;
                    return;
                }
                let end = (start + chunk).min(n);
                let saved = node.children.clone();
                let mut comp = Vec::with_capacity(n - (end - start));
                comp.extend_from_slice(&saved[..start]);
                comp.extend_from_slice(&saved[end..]);
                if !comp.is_empty() {
                    node.children = comp;
                    *steps += 1;
                    if fails(&node.render()) {
                        gran = gran.saturating_sub(1).max(2);
                        reduced = true;
                        break;
                    }
                    node.children = saved;
                }
                start = end;
            }
            if reduced {
                continue;
            }
            if gran >= n {
                break;
            }
            gran = (gran * 2).min(n);
        }
        // Recurse into surviving children top-down.
        for i in 0..node.children.len() {
            if *steps >= self.max_steps {
                *truncated = true;
                return;
            }
            let mut child = node.children[i].clone();
            if !child.children.is_empty() {
                self.ddmin_children(&mut child, fails, steps, truncated);
                node.children[i] = child;
            }
        }
    }
}
