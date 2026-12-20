//! Attenuated BLAKE3-HMAC grant capabilities (`GrantMacaroon`; FW-71.05, A4-5).
//!
//! Monotonically attenuates a `GrantSet`'s unordered `UsePermission` mask and temperature regime
//! window `[t_lo, t_hi]` up to `MAX_CAVEAT_DEPTH = 16`. Never holds `AdmittedColor` or `Color`.

use super::{GrantSet, UsePermission};
use crate::claim::ClaimId;
use crate::passport::{JCur, jstr};
use crate::refusal::{Refusal, RefusalCode, Result};
use std::fmt::Write as _;

pub const MAX_CAVEAT_DEPTH: usize = 16;
const ROOT_DOMAIN: &str = "org.franken-chemistry.macaroon.root.v1";
const CAVEAT_DOMAIN: &str = "org.franken-chemistry.macaroon.caveat.v1";

fn perm_bit(p: UsePermission) -> u8 {
    match p {
        UsePermission::SeedPrior => 1,
        UsePermission::Rank => 2,
        UsePermission::AnchoredDelta => 4,
        UsePermission::AbsoluteThreshold => 8,
    }
}

/// Build an unordered bitmask over `UsePermission` labels (subset meet = bitwise AND).
#[must_use]
pub fn permission_mask(perms: &[UsePermission]) -> u8 {
    perms.iter().fold(0u8, |m, &p| m | perm_bit(p))
}

fn refused(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::PermissionExceeded,
        reason,
        "Present an un-tampered GrantMacaroon attenuated within depth <= 16 and the requested regime.",
    )
}

fn hex_of(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes { let _ = write!(s, "{b:02x}"); }
    s
}

fn parse_hex32(s: &str) -> Result<[u8; 32]> {
    if s.len() != 64 { return Err(refused("macaroon tag must be 64 hex chars")); }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).map_err(|_| refused("invalid macaroon hex"))?;
    }
    Ok(out)
}

/// What a bearer asks a token to authorize. [`GrantMacaroon::verify`] checks every field: a token speaks only for the
/// claim and policy it was minted for, and for a bound subject only when the request names that subject.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MacaroonRequest<'a> {
    pub claim: ClaimId,
    pub policy_fingerprint: &'a str,
    pub permission: UsePermission,
    pub temp_k: f64,
    pub subject: Option<&'a str>,
}

/// Monotone attenuation caveat matching `FChem.Lattice.attenuate` (`galois_sound`).
#[derive(Clone, Debug, PartialEq)]
pub enum CaveatKind {
    RestrictPerms(u8),
    RestrictTempK { min_k: f64, max_k: f64 },
    BindSubject(String),
}

impl CaveatKind {
    fn canonical(&self) -> Result<String> {
        match self {
            Self::RestrictPerms(m) => Ok(format!("perms:{m}")),
            Self::RestrictTempK { min_k, max_k } => {
                if !(min_k.is_finite() && max_k.is_finite() && min_k <= max_k) {
                    return Err(refused("non-finite or inverted temperature caveat"));
                }
                Ok(format!("temp:{:016x}:{:016x}", min_k.to_bits(), max_k.to_bits()))
            }
            Self::BindSubject(s) if !s.trim().is_empty() => Ok(format!("subj:{s}")),
            Self::BindSubject(_) => Err(refused("blank subject caveat")),
        }
    }
    fn parse_canonical(s: &str) -> Result<Self> {
        if let Some(m) = s.strip_prefix("perms:") {
            let v: u8 = m.parse().map_err(|_| refused("bad perms caveat"))?;
            Ok(Self::RestrictPerms(v))
        } else if let Some(rest) = s.strip_prefix("temp:") {
            let (a, b) = rest.split_once(':').ok_or_else(|| refused("bad temp caveat"))?;
            let min_k = f64::from_bits(u64::from_str_radix(a, 16).map_err(|_| refused("bad temp min"))?);
            let max_k = f64::from_bits(u64::from_str_radix(b, 16).map_err(|_| refused("bad temp max"))?);
            Ok(Self::RestrictTempK { min_k, max_k })
        } else if let Some(sub) = s.strip_prefix("subj:") {
            Ok(Self::BindSubject(sub.to_owned()))
        } else {
            Err(refused(format!("unknown macaroon caveat `{s}`")))
        }
    }
}

/// BLAKE3-HMAC attenuated grant capability (zero authority amplification; depth <= 16).
#[derive(Clone, Debug, PartialEq)]
pub struct GrantMacaroon {
    claim_id: String,
    policy_fingerprint: String,
    root_perms: u8,
    root_t_lo: f64,
    root_t_hi: f64,
    caveats: Vec<CaveatKind>,
    signature: [u8; 32],
}

fn root_sig(key: &[u8; 32], claim_id: &str, policy: &str, perms: u8, t_lo: f64, t_hi: f64) -> [u8; 32] {
    let mut buf = Vec::with_capacity(96 + claim_id.len() + policy.len());
    buf.extend_from_slice(key);
    buf.extend_from_slice(claim_id.as_bytes());
    buf.push(0);
    buf.extend_from_slice(policy.as_bytes());
    buf.push(perms);
    buf.extend_from_slice(&t_lo.to_bits().to_le_bytes());
    buf.extend_from_slice(&t_hi.to_bits().to_le_bytes());
    *fs_blake3::hash_domain(ROOT_DOMAIN, &buf).as_bytes()
}

fn step_sig(prev: &[u8; 32], caveat_canon: &str) -> [u8; 32] {
    let mut buf = Vec::with_capacity(32 + caveat_canon.len());
    buf.extend_from_slice(prev);
    buf.extend_from_slice(caveat_canon.as_bytes());
    *fs_blake3::hash_domain(CAVEAT_DOMAIN, &buf).as_bytes()
}

impl GrantMacaroon {
    /// Mint a root macaroon bound to a `GrantSet`'s granted permissions and temperature window.
    pub fn mint_from_grant_set(grants: &GrantSet, root_key: &[u8; 32], t_lo: f64, t_hi: f64) -> Result<Self> {
        let mut mask = 0u8;
        for kind in UsePermission::KINDS {
            if grants.holds(kind) { mask |= perm_bit(kind); }
        }
        Self::mint_scoped(grants.claim(), grants.policy_fingerprint(), mask, root_key, t_lo, t_hi)
    }

    /// Mint a root macaroon over explicit claim/policy/permission mask (crate-verified invariants).
    pub fn mint_scoped(
        claim: ClaimId, policy_fingerprint: &str, root_perms: u8, root_key: &[u8; 32], t_lo: f64, t_hi: f64,
    ) -> Result<Self> {
        if !(t_lo.is_finite() && t_hi.is_finite() && t_lo <= t_hi) {
            return Err(refused("non-finite or inverted root temperature window"));
        }
        let claim_id = claim.display();
        let signature = root_sig(root_key, &claim_id, policy_fingerprint, root_perms, t_lo, t_hi);
        Ok(Self {
            claim_id, policy_fingerprint: policy_fingerprint.to_owned(),
            root_perms, root_t_lo: t_lo, root_t_hi: t_hi, caveats: Vec::new(), signature,
        })
    }

    /// Append one attenuating caveat, chaining the BLAKE3 tag (refuses beyond depth 16).
    pub fn attenuate(&self, caveat: CaveatKind) -> Result<Self> {
        if self.caveats.len() >= MAX_CAVEAT_DEPTH {
            return Err(refused(format!("macaroon caveat depth exceeds maximum {MAX_CAVEAT_DEPTH}")));
        }
        let canon = caveat.canonical()?;
        let mut next = self.clone();
        next.signature = step_sig(&self.signature, &canon);
        next.caveats.push(caveat);
        Ok(next)
    }

    /// Re-derive the chained MAC from `root_key`, apply every caveat, and authorize `request`.
    pub fn verify(&self, root_key: &[u8; 32], request: &MacaroonRequest<'_>) -> Result<()> {
        let (requested, temp_k) = (request.permission, request.temp_k);
        if self.caveats.len() > MAX_CAVEAT_DEPTH {
            return Err(refused("macaroon exceeds MAX_CAVEAT_DEPTH"));
        }
        if !(self.root_t_lo.is_finite() && self.root_t_hi.is_finite() && self.root_t_lo <= self.root_t_hi && temp_k.is_finite()) {
            return Err(refused("invalid temperature bounds"));
        }
        let mut sig = root_sig(root_key, &self.claim_id, &self.policy_fingerprint, self.root_perms, self.root_t_lo, self.root_t_hi);
        let (mut perms, mut lo, mut hi) = (self.root_perms, self.root_t_lo, self.root_t_hi);
        for cav in &self.caveats {
            let canon = cav.canonical()?;
            sig = step_sig(&sig, &canon);
            match cav {
                CaveatKind::RestrictPerms(m) => perms &= *m,
                CaveatKind::RestrictTempK { min_k, max_k } => {
                    lo = lo.max(*min_k);
                    hi = hi.min(*max_k);
                }
                CaveatKind::BindSubject(_) => {}
            }
        }
        let bound_elsewhere = self.caveats.iter().find_map(|cav| match cav {
            CaveatKind::BindSubject(s) if request.subject != Some(s.as_str()) => Some(s),
            _ => None,
        });
        // Compare every byte, so the time taken says nothing about where a forged tag first differs.
        if sig.iter().zip(&self.signature).fold(0u8, |diff, (a, b)| diff | (a ^ b)) != 0 {
            return Err(refused("macaroon signature verification failed (tampered, stripped, or spliced caveat)"));
        }
        if self.claim_id != request.claim.display() || self.policy_fingerprint != request.policy_fingerprint {
            return Err(refused(format!(
                "macaroon was minted for claim `{}` under policy `{}`, not for the requested claim and policy",
                self.claim_id, self.policy_fingerprint
            )));
        }
        if let Some(subject) = bound_elsewhere {
            return Err(refused(format!(
                "macaroon is bound to subject `{subject}`, not to the requested {:?}",
                request.subject
            )));
        }
        if (perms & perm_bit(requested)) == 0 {
            return Err(refused(format!("permission `{requested}` not present after attenuation")));
        }
        if !(lo <= temp_k && temp_k <= hi) {
            return Err(refused(format!("temperature {temp_k} K outside attenuated window [{lo}, {hi}] K")));
        }
        Ok(())
    }

    #[must_use] pub fn caveats(&self) -> &[CaveatKind] { &self.caveats }
    #[must_use] pub fn signature_hex(&self) -> String { hex_of(&self.signature) }

    /// Canonical JSON wire form for serialization & tamper-detection tests.
    pub fn to_json(&self) -> Result<String> {
        let mut cavs = Vec::with_capacity(self.caveats.len());
        for c in &self.caveats { cavs.push(jstr(&c.canonical()?)); }
        Ok(format!(
            "{{\"claim_id\":{},\"policy\":{},\"root_perms\":{},\"root_t_lo\":{},\"root_t_hi\":{},\"caveats\":[{}],\"sig\":{}}}",
            jstr(&self.claim_id), jstr(&self.policy_fingerprint), jstr(&self.root_perms.to_string()),
            jstr(&format!("{:016x}", self.root_t_lo.to_bits())), jstr(&format!("{:016x}", self.root_t_hi.to_bits())),
            cavs.join(","), jstr(&hex_of(&self.signature)),
        ))
    }

    /// Deserialize a wire JSON macaroon (caller MUST call `verify` before trusting).
    pub fn from_json(json: &str) -> Result<Self> {
        let mut c = JCur::new(json);
        let (mut cl, mut po, mut rp, mut lo, mut hi, mut cv, mut sg) = (None, None, None, None, None, None, None);
        c.obj(|k, c| match k {
            "claim_id" => { cl = Some(c.string()?); Ok(()) } "policy" => { po = Some(c.string()?); Ok(()) }
            "root_perms" => { rp = Some(c.string()?); Ok(()) } "root_t_lo" => { lo = Some(c.string()?); Ok(()) }
            "root_t_hi" => { hi = Some(c.string()?); Ok(()) } "caveats" => { cv = Some(c.str_array()?); Ok(()) }
            "sig" => { sg = Some(c.string()?); Ok(()) } o => Err(format!("bad macaroon key `{o}`")),
        }).map_err(refused)?;
        c.end().map_err(refused)?;
        let root_perms: u8 = rp.ok_or_else(|| refused("missing root_perms"))?.parse().map_err(|_| refused("bad root_perms"))?;
        let root_t_lo = f64::from_bits(u64::from_str_radix(&lo.ok_or_else(|| refused("missing root_t_lo"))?, 16).map_err(|_| refused("bad root_t_lo"))?);
        let root_t_hi = f64::from_bits(u64::from_str_radix(&hi.ok_or_else(|| refused("missing root_t_hi"))?, 16).map_err(|_| refused("bad root_t_hi"))?);
        let mut caveats = Vec::new();
        for s in cv.ok_or_else(|| refused("missing caveats"))? { caveats.push(CaveatKind::parse_canonical(&s)?); }
        let signature = parse_hex32(&sg.ok_or_else(|| refused("missing sig"))?)?;
        Ok(Self {
            claim_id: cl.ok_or_else(|| refused("missing claim_id"))?,
            policy_fingerprint: po.ok_or_else(|| refused("missing policy"))?,
            root_perms, root_t_lo, root_t_hi, caveats, signature,
        })
    }
}
