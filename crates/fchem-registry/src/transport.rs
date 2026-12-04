//! Purpose- and property-specific transport guards (§30.8 ED-14; BD-552.06).
//!
//! These checks return no transported value and grant no empirical authority. The only positive M0 path establishes
//! preservation of a named exact graph invariant between rechecked canonical graph receipts. Physical evidence is
//! never merged, even for identical graphs; registered property-transfer models belong to a later slice.

use crate::equivalence::{
    EquivalenceClass, EquivalenceClassId, EquivalencePurpose, NormalizationReceipt,
};
use crate::{Refusal, RefusalCode};
use fchem_formulation::IngredientId;

/// Only model-free graph invariants. No material property, measurement or unspecified scientific name fits here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExactGraphInvariant {
    ElementComposition,
    FormalCharge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportRequest {
    ExactGraphInvariant(ExactGraphInvariant),
    /// Always refused at M0. A name or a PropertyTransfer purpose is not a registered transfer model.
    Property(String),
    /// Always refused: graph or retrieval equivalence is not physical measurement-event identity.
    MergePhysicalEvidence,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportQuery {
    pub source: IngredientId,
    pub target: IngredientId,
    pub request: TransportRequest,
}

/// A preservation proof bound to the exact class, source, target and invariant; not deserializable or constructible
/// from a Boolean assertion. Both receipts have private checked contents, including revalidation on decode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphInvariantProof {
    class: EquivalenceClassId,
    source: IngredientId,
    target: IngredientId,
    invariant: ExactGraphInvariant,
}

impl GraphInvariantProof {
    pub fn verify(
        class: &EquivalenceClass,
        source: &NormalizationReceipt,
        target: &NormalizationReceipt,
        invariant: ExactGraphInvariant,
    ) -> Result<Self, Refusal> {
        if class.purpose() != &EquivalencePurpose::CanonicalGraphIdentity
            || source.class() != class
            || target.class() != class
            || source.source() != target.source()
        {
            return Err(refuse(
                "the receipts do not establish the same canonical graph under this class",
            ));
        }
        // Equal open graphs are not closed chemical compositions. Honor the graph owner's projection boundary
        // before proving either invariant of the complete species; attachment sites cannot stand for atoms.
        for receipt in [source, target] {
            let text = std::str::from_utf8(receipt.preimage())
                .map_err(|_| refuse("a canonical graph receipt has no UTF-8 molecular preimage"))?;
            let molecule = fchem_molgraph::read_smiles(text)
                .map_err(|_| refuse("the molecular preimage cannot be replayed"))?;
            molecule.formula().map_err(|_| refuse(
                "the requested invariant requires a closed molecular composition; open attachment sites have no complete species formula",
            ))?;
        }
        Ok(Self {
            class: class.id(),
            source: source.source().id(),
            target: target.source().id(),
            invariant,
        })
    }
}

/// Every answer, including a refusal, reports the relation and whether any preservation rule was applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransportReport {
    pub class: EquivalenceClassId,
    pub purpose: EquivalencePurpose,
    pub query: TransportQuery,
    pub rule: Option<&'static str>,
    pub outcome: Result<(), Refusal>,
}

pub fn check_transport(
    class: &EquivalenceClass,
    query: TransportQuery,
    proof: Option<&GraphInvariantProof>,
) -> TransportReport {
    let valid = match (&query.request, proof) {
        (TransportRequest::ExactGraphInvariant(invariant), Some(proof)) => {
            class.purpose() == &EquivalencePurpose::CanonicalGraphIdentity
                && proof.class == class.id()
                && proof.source == query.source
                && proof.target == query.target
                && proof.invariant == *invariant
        }
        _ => false,
    };
    let rule = valid.then_some("canonical-graph-exact-invariant.v1");
    let outcome = if valid {
        Ok(())
    } else {
        Err(refuse(match &query.request {
            TransportRequest::MergePhysicalEvidence => {
                "equivalence never merges physical evidence; use measurement-event identity"
            }
            TransportRequest::Property(_) => {
                "no registered property-transfer model is available at M0; retrieval and purpose declarations carry no property authority"
            }
            TransportRequest::ExactGraphInvariant(_) => {
                "an exact graph invariant requires a matching canonical-graph preservation proof"
            }
        }))
    };
    TransportReport {
        class: class.id(),
        purpose: class.purpose().clone(),
        query,
        rule,
        outcome,
    }
}

fn refuse(reason: &str) -> Refusal {
    Refusal::new(
        RefusalCode::EquivalenceTransport,
        reason,
        "Keep the actual species and independent observations; recompute an exact graph invariant from checked graph receipts, or obtain a registered property-, condition- and state-specific transfer model.",
    )
}
