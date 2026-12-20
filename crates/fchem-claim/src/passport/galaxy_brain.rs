//! Progressive-disclosure Galaxy-Brain Transparency Card renderer (`fchem.galaxy-brain.v1`; FW-72.11).

use std::fmt::Write as _;
use super::{JCur, b3_hex_domain, jstr};

pub const GALAXY_BRAIN_SCHEMA: &str = "fchem.galaxy-brain.v1";
const DOMAIN_TAG: &str = "org.franken-chemistry.galaxy-brain.v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DisclosureLevel { Level0TrafficLight = 0, Level1PlainEnglish = 1, Level2MathCard = 2, Level3JsonLedger = 3 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrafficLight { Green, Amber, Red, Grey }

impl TrafficLight {
    #[must_use] pub const fn as_str(self) -> &'static str { match self { Self::Green => "green", Self::Amber => "amber", Self::Red => "red", Self::Grey => "grey" } }
    #[must_use] pub const fn badge(self) -> &'static str { match self { Self::Green => "[GREEN]", Self::Amber => "[AMBER]", Self::Red => "[RED]", Self::Grey => "[GREY]" } }
    fn parse(s: &str) -> Result<Self, String> { match s { "green" => Ok(Self::Green), "amber" => Ok(Self::Amber), "red" => Ok(Self::Red), "grey" => Ok(Self::Grey), o => Err(format!("bad light `{o}`")) } }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubstitutedTerm { symbol: String, value: String, unit: String, note: String }

impl SubstitutedTerm {
    #[must_use] pub fn new(symbol: impl Into<String>, value: impl Into<String>, unit: impl Into<String>, note: impl Into<String>) -> Self {
        Self { symbol: symbol.into(), value: value.into(), unit: unit.into(), note: note.into() }
    }
    #[must_use] pub fn symbol(&self) -> &str { &self.symbol }
    #[must_use] pub fn value(&self) -> &str { &self.value }
    #[must_use] pub fn unit(&self) -> &str { &self.unit }
    #[must_use] pub fn note(&self) -> &str { &self.note }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardInputs {
    pub light: TrafficLight, pub title: String, pub summary: String, pub equation_unicode: String, pub equation_latex: String,
    pub substitutions: Vec<SubstitutedTerm>, pub assumptions: Vec<String>, pub flip_condition: String,
    pub claim_id: String, pub evidence_id: String, pub policy_id: String, pub trace_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GalaxyBrainCard {
    light: TrafficLight, title: String, summary: String, equation_unicode: String, equation_latex: String,
    substitutions: Vec<SubstitutedTerm>, assumptions: Vec<String>, flip_condition: String,
    claim_id: String, evidence_id: String, policy_id: String, trace_id: String, ledger_digest: String,
}

impl GalaxyBrainCard {
    #[must_use]
    pub fn new(i: CardInputs) -> Self {
        let mut c = Self {
            light: i.light, title: i.title, summary: i.summary, equation_unicode: i.equation_unicode, equation_latex: i.equation_latex,
            substitutions: i.substitutions, assumptions: i.assumptions, flip_condition: i.flip_condition,
            claim_id: i.claim_id, evidence_id: i.evidence_id, policy_id: i.policy_id, trace_id: i.trace_id, ledger_digest: String::new(),
        };
        c.ledger_digest = b3_hex_domain(DOMAIN_TAG, c.canonical_body_json().as_bytes());
        c
    }
    #[must_use] pub const fn light(&self) -> TrafficLight { self.light }
    #[must_use] pub fn title(&self) -> &str { &self.title }
    #[must_use] pub fn flip_condition(&self) -> &str { &self.flip_condition }
    #[must_use] pub fn ledger_digest(&self) -> &str { &self.ledger_digest }
    #[must_use] pub fn claim_id(&self) -> &str { &self.claim_id }
    #[must_use] pub fn evidence_id(&self) -> &str { &self.evidence_id }
    #[must_use] pub fn policy_id(&self) -> &str { &self.policy_id }
    #[must_use] pub fn trace_id(&self) -> &str { &self.trace_id }

    fn canonical_body_json(&self) -> String {
        let subs: Vec<String> = self.substitutions.iter().map(|t| format!(
            "{{\"symbol\":{},\"value\":{},\"unit\":{},\"note\":{}}}", jstr(&t.symbol), jstr(&t.value), jstr(&t.unit), jstr(&t.note)
        )).collect();
        let assump: Vec<String> = self.assumptions.iter().map(|a| jstr(a)).collect();
        format!(
            "{{\"schema\":{},\"display_only\":true,\"traffic_light\":{},\"title\":{},\"summary\":{},\"equation_unicode\":{},\"equation_latex\":{},\"substitutions\":[{}],\"assumptions\":[{}],\"flip_condition\":{},\"artifact_links\":{{\"claim_id\":{},\"evidence_id\":{},\"policy_id\":{},\"trace_id\":{}}}}}",
            jstr(GALAXY_BRAIN_SCHEMA), jstr(self.light.as_str()), jstr(&self.title), jstr(&self.summary),
            jstr(&self.equation_unicode), jstr(&self.equation_latex), subs.join(","), assump.join(","),
            jstr(&self.flip_condition), jstr(&self.claim_id), jstr(&self.evidence_id), jstr(&self.policy_id), jstr(&self.trace_id),
        )
    }

    #[must_use]
    pub fn render_json(&self) -> String {
        let b = self.canonical_body_json();
        format!("{},\"ledger_digest\":{}}}", b.strip_suffix('}').unwrap_or(&b), jstr(&self.ledger_digest))
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut c = JCur::new(json);
        let (mut sc, mut do_ok, mut li, mut ti, mut su) = (None, None, None, None, None);
        let (mut eu, mut el, mut sb, mut as_, mut fl) = (None, None, None, None, None);
        let (mut cl, mut ev, mut po, mut tr, mut dg) = (None, None, None, None, None);
        c.obj(|k, c| match k {
            "schema" => { sc = Some(c.string()?); Ok(()) } "display_only" => { do_ok = Some(c.bool_val()?); Ok(()) }
            "traffic_light" => { li = Some(TrafficLight::parse(&c.string()?)?); Ok(()) }
            "title" => { ti = Some(c.string()?); Ok(()) } "summary" => { su = Some(c.string()?); Ok(()) }
            "equation_unicode" => { eu = Some(c.string()?); Ok(()) } "equation_latex" => { el = Some(c.string()?); Ok(()) }
            "flip_condition" => { fl = Some(c.string()?); Ok(()) } "ledger_digest" => { dg = Some(c.string()?); Ok(()) }
            "assumptions" => { as_ = Some(c.str_array()?); Ok(()) }
            "substitutions" => {
                let mut v = Vec::new();
                c.arr(|c| {
                    let (mut sy, mut va, mut un, mut no) = (String::new(), String::new(), String::new(), String::new());
                    c.obj(|tk, c| match tk {
                        "symbol" => { sy = c.string()?; Ok(()) } "value" => { va = c.string()?; Ok(()) }
                        "unit" => { un = c.string()?; Ok(()) } "note" => { no = c.string()?; Ok(()) }
                        o => Err(format!("bad sub key `{o}`")),
                    })?;
                    v.push(SubstitutedTerm::new(sy, va, un, no)); Ok(())
                })?;
                sb = Some(v); Ok(())
            }
            "artifact_links" => c.obj(|lk, c| match lk {
                "claim_id" => { cl = Some(c.string()?); Ok(()) } "evidence_id" => { ev = Some(c.string()?); Ok(()) }
                "policy_id" => { po = Some(c.string()?); Ok(()) } "trace_id" => { tr = Some(c.string()?); Ok(()) }
                o => Err(format!("bad link key `{o}`")),
            }),
            o => Err(format!("bad card key `{o}`")),
        })?;
        c.end()?;
        if sc.as_deref() != Some(GALAXY_BRAIN_SCHEMA) || do_ok != Some(true) { return Err("invalid card header".into()); }
        let card = Self::new(CardInputs {
            light: li.ok_or("missing light")?, title: ti.ok_or("missing title")?, summary: su.ok_or("missing summary")?,
            equation_unicode: eu.ok_or("missing eq_u")?, equation_latex: el.ok_or("missing eq_l")?,
            substitutions: sb.ok_or("missing subs")?, assumptions: as_.ok_or("missing assumptions")?,
            flip_condition: fl.ok_or("missing flip")?, claim_id: cl.ok_or("missing claim_id")?,
            evidence_id: ev.ok_or("missing evidence_id")?, policy_id: po.ok_or("missing policy_id")?, trace_id: tr.ok_or("missing trace_id")?,
        });
        if let Some(d) = dg && d != card.ledger_digest { return Err(format!("ledger_digest mismatch `{d}`")); }
        Ok(card)
    }

    #[must_use]
    pub fn render_tui(&self, level: DisclosureLevel) -> String {
        if level == DisclosureLevel::Level3JsonLedger { return self.render_json(); }
        let mut s = format!("{} {}", self.light.badge(), self.title);
        if level >= DisclosureLevel::Level1PlainEnglish { let _ = write!(s, "\n  Summary: {}\n  Flip: {}", self.summary, self.flip_condition); }
        if level >= DisclosureLevel::Level2MathCard {
            let _ = write!(s, "\n  Eq: {}", self.equation_unicode);
            for t in &self.substitutions { let _ = write!(s, "\n    {} = {} {} ({})", t.symbol, t.value, t.unit, t.note); }
            for a in &self.assumptions { let _ = write!(s, "\n    * {a}"); }
            let _ = write!(s, "\n  Digest: {}", self.ledger_digest);
        }
        s
    }

    #[must_use]
    pub fn render_markdown(&self, level: DisclosureLevel) -> String {
        if level == DisclosureLevel::Level3JsonLedger { return format!("```json\n{}\n```", self.render_json()); }
        let mut s = format!("### {} {}", self.light.badge(), self.title);
        if level >= DisclosureLevel::Level1PlainEnglish { let _ = write!(s, "\n\n{}\n\n**Flip condition:** {}", self.summary, self.flip_condition); }
        if level >= DisclosureLevel::Level2MathCard {
            let _ = write!(s, "\n\n$$\n{}\n$$\n\n`{}`", self.equation_latex, self.equation_unicode);
            if !self.substitutions.is_empty() {
                s.push_str("\n\n| Symbol | Value | Unit | Note |\n|---|---|---|---|\n");
                for t in &self.substitutions { let _ = writeln!(s, "| `{}` | `{}` | {} | {} |", t.symbol, t.value, t.unit, t.note); }
            }
            if !self.assumptions.is_empty() {
                s.push_str("\n**Assumptions:**\n");
                for a in &self.assumptions { let _ = writeln!(s, "- {a}"); }
            }
            let _ = write!(s, "\n*Links:* claim=`{}` evidence=`{}` policy=`{}` trace=`{}` digest=`{}`",
                self.claim_id, self.evidence_id, self.policy_id, self.trace_id, self.ledger_digest);
        }
        s
    }
}
