//! Unified FrankenSuite Artifact Graph (`fchem.artifact-graph.v1`; FW-72.11).

use std::collections::BTreeSet;
use super::{JCur, b3_hex_domain, jstr};

pub const ARTIFACT_GRAPH_SCHEMA: &str = "fchem.artifact-graph.v1";
const NODE_DOMAIN: &str = "org.franken-chemistry.artifact-node.v1";
const GRAPH_DOMAIN: &str = "org.franken-chemistry.artifact-graph.v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactNode {
    claim_id: String, evidence_id: String, policy_id: String, trace_id: String,
    parent_digests: Vec<String>, node_digest: String,
}

impl ArtifactNode {
    #[must_use]
    pub fn new(cl: impl Into<String>, ev: impl Into<String>, po: impl Into<String>, tr: impl Into<String>, mut pa: Vec<String>) -> Self {
        pa.sort(); pa.dedup();
        let mut n = Self { claim_id: cl.into(), evidence_id: ev.into(), policy_id: po.into(), trace_id: tr.into(), parent_digests: pa, node_digest: String::new() };
        n.node_digest = n.compute_digest(); n
    }
    #[must_use]
    pub fn compute_digest(&self) -> String {
        let ps: Vec<String> = self.parent_digests.iter().map(|p| jstr(p)).collect();
        let p = format!("{{\"claim_id\":{},\"evidence_id\":{},\"policy_id\":{},\"trace_id\":{},\"parent_digests\":[{}]}}",
            jstr(&self.claim_id), jstr(&self.evidence_id), jstr(&self.policy_id), jstr(&self.trace_id), ps.join(","));
        b3_hex_domain(NODE_DOMAIN, p.as_bytes())
    }
    #[must_use] pub fn claim_id(&self) -> &str { &self.claim_id }
    #[must_use] pub fn evidence_id(&self) -> &str { &self.evidence_id }
    #[must_use] pub fn policy_id(&self) -> &str { &self.policy_id }
    #[must_use] pub fn trace_id(&self) -> &str { &self.trace_id }
    #[must_use] pub fn parent_digests(&self) -> &[String] { &self.parent_digests }
    #[must_use] pub fn node_digest(&self) -> &str { &self.node_digest }
    fn render_json(&self) -> String {
        let ps: Vec<String> = self.parent_digests.iter().map(|p| jstr(p)).collect();
        format!("{{\"claim_id\":{},\"evidence_id\":{},\"policy_id\":{},\"trace_id\":{},\"parent_digests\":[{}],\"node_digest\":{}}}",
            jstr(&self.claim_id), jstr(&self.evidence_id), jstr(&self.policy_id), jstr(&self.trace_id), ps.join(","), jstr(&self.node_digest))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArtifactGraph { nodes: Vec<ArtifactNode> }

impl ArtifactGraph {
    #[must_use] pub fn new() -> Self { Self { nodes: Vec::new() } }
    #[must_use] pub fn nodes(&self) -> &[ArtifactNode] { &self.nodes }

    pub fn push(&mut self, n: ArtifactNode) -> Result<&ArtifactNode, String> {
        if n.claim_id.trim().is_empty() || n.evidence_id.trim().is_empty() || n.policy_id.trim().is_empty() || n.trace_id.trim().is_empty() {
            return Err("artifact node requires non-empty claim/evidence/policy/trace IDs".into());
        }
        if n.node_digest != n.compute_digest() { return Err("node digest mismatch".into()); }
        let known: BTreeSet<&str> = self.nodes.iter().map(|x| x.node_digest.as_str()).collect();
        if known.contains(n.node_digest.as_str()) { return Err("duplicate node digest".into()); }
        for p in &n.parent_digests { if !known.contains(p.as_str()) { return Err(format!("missing parent `{p}`")); } }
        self.nodes.push(n); Ok(self.nodes.last().expect("pushed"))
    }

    #[must_use]
    pub fn root_digest(&self) -> String {
        let mut b = String::new();
        for n in &self.nodes { b.push_str(&n.node_digest); b.push('\n'); }
        b3_hex_domain(GRAPH_DOMAIN, b.as_bytes())
    }

    pub fn check_integrity(&self) -> Result<(), String> {
        let mut seen = BTreeSet::new();
        for n in &self.nodes {
            if n.claim_id.trim().is_empty() || n.evidence_id.trim().is_empty() || n.policy_id.trim().is_empty() || n.trace_id.trim().is_empty() {
                return Err("empty identity field".into());
            }
            if n.node_digest != n.compute_digest() { return Err("tampered node digest".into()); }
            for p in &n.parent_digests { if !seen.contains(p.as_str()) { return Err(format!("broken parent `{p}`")); } }
            if !seen.insert(n.node_digest.as_str()) { return Err("duplicate node".into()); }
        }
        Ok(())
    }

    #[must_use]
    pub fn render_json(&self) -> String {
        let items: Vec<String> = self.nodes.iter().map(ArtifactNode::render_json).collect();
        format!("{{\"schema\":{},\"root_digest\":{},\"nodes\":[{}]}}", jstr(ARTIFACT_GRAPH_SCHEMA), jstr(&self.root_digest()), items.join(","))
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut c = JCur::new(json);
        let (mut sc, mut rd, mut ns) = (None, None, None);
        c.obj(|k, c| match k {
            "schema" => { sc = Some(c.string()?); Ok(()) } "root_digest" => { rd = Some(c.string()?); Ok(()) }
            "nodes" => {
                let mut out = Vec::new();
                c.arr(|c| {
                    let (mut cl, mut ev, mut po, mut tr, mut pa, mut nd) = (None, None, None, None, None, None);
                    c.obj(|nk, c| match nk {
                        "claim_id" => { cl = Some(c.string()?); Ok(()) } "evidence_id" => { ev = Some(c.string()?); Ok(()) }
                        "policy_id" => { po = Some(c.string()?); Ok(()) } "trace_id" => { tr = Some(c.string()?); Ok(()) }
                        "parent_digests" => { pa = Some(c.str_array()?); Ok(()) } "node_digest" => { nd = Some(c.string()?); Ok(()) }
                        o => Err(format!("bad node key `{o}`")),
                    })?;
                    let built = ArtifactNode::new(cl.ok_or("claim_id")?, ev.ok_or("evidence_id")?, po.ok_or("policy_id")?, tr.ok_or("trace_id")?, pa.ok_or("parent_digests")?);
                    if let Some(d) = nd && d != built.node_digest { return Err(format!("node_digest mismatch `{d}`")); }
                    out.push(built); Ok(())
                })?;
                ns = Some(out); Ok(())
            }
            o => Err(format!("bad graph key `{o}`")),
        })?;
        c.end()?;
        if sc.as_deref() != Some(ARTIFACT_GRAPH_SCHEMA) { return Err("wrong schema".into()); }
        let mut g = Self::new();
        for n in ns.ok_or("missing nodes")? { g.push(n)?; }
        if let Some(r) = rd && r != g.root_digest() { return Err(format!("root_digest mismatch `{r}`")); }
        g.check_integrity()?; Ok(g)
    }
}
