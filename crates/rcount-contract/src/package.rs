//! Package metadata and the source interface used by the audit verifier.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RcountManifest {
    pub rcount_version: String,
    pub jurisdiction: Jurisdiction,
    pub election: Election,
    pub status: String,
    pub hash_algorithm: String,
    pub content_hash: String,
    pub created_by: CreatedBy,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Jurisdiction {
    pub country: String,
    pub state: String,
    pub county: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Election {
    pub date: String,
    #[serde(rename = "type")]
    pub election_type: String,
    pub scope: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatedBy {
    pub tool: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceIndex {
    pub sources: Vec<SourceEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceEntry {
    pub source_id: String,
    pub path: String,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackageHashes {
    pub package_content_hash: String,
    pub contest_count: usize,
    pub reporting_unit_count: usize,
    pub batch_count: usize,
    pub lineage_count: usize,
    #[serde(default)]
    pub rhist_ref_count: usize,
    #[serde(default)]
    pub rctx_ref_count: usize,
    pub inclusion_proof_count: usize,
    pub cvr_count: usize,
    #[serde(default)]
    pub audit_algorithm_run_count: usize,
    pub rla_audit_count: usize,
    pub manual_audit_count: usize,
    #[serde(default)]
    pub batch_comparison_audit_count: usize,
    pub summary_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceCheck {
    pub source_id: String,
    pub path: String,
    pub sha256: String,
}

/// Supplies a decoded package and checks the hashes of its original sources.
pub trait AuditPackageSource {
    type Error: std::fmt::Display;

    fn read_package(&self) -> Result<(RcountManifest, crate::RcountPackage), Self::Error>;
    fn verify_source_index(&self) -> Result<Vec<SourceCheck>, Self::Error>;
}

/// Ledger validation required by audit and district aggregation.
pub trait LedgerValidator {
    fn verify_package(
        &self,
        package: &crate::RcountPackage,
    ) -> Result<crate::VerificationReport, crate::RcountCoreError>;
    fn verify_jurisdiction_total(
        &self,
        contest_id: &str,
        reporting_unit_id: &str,
        summaries: &[crate::Summary],
    ) -> Result<Vec<crate::EquationPass>, crate::RcountCoreError>;
    fn verify_canvass_correction_event(
        &self,
        package: &crate::RcountPackage,
    ) -> Result<crate::EquationPass, crate::RcountCoreError>;
    fn verify_lineage_conservation(
        &self,
        package: &crate::RcountPackage,
    ) -> Result<Vec<crate::EquationPass>, crate::RcountCoreError>;
}
