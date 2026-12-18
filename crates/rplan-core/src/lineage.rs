//! Algorithm lineage records and their canonical field checks.

use crate::{canonical_sha256, RplanCoreError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuditError {
    #[error("core error: {0}")]
    Core(#[from] RplanCoreError),
    #[error("certificate content hash error: {0}")]
    Hash(String),
    #[error("certificate schema version mismatch: {0}")]
    CertificateSchema(String),
    #[error("certificate id mismatch: expected {expected}, found {found}")]
    CertificateIdMismatch { expected: String, found: String },
    #[error("certificate content hash mismatch: expected {expected}, found {found}")]
    CertificateContentHashMismatch { expected: String, found: String },
    #[error("certificate plan hash mismatch: expected {expected}, found {found}")]
    CertificatePlanHashMismatch { expected: String, found: String },
    #[error("certificate plan schema mismatch: expected {expected}, found {found}")]
    CertificatePlanSchemaMismatch { expected: String, found: String },
    #[error("certificate context hash mismatch: expected {expected}, found {found}")]
    CertificateContextHashMismatch { expected: String, found: String },
    #[error("certificate requires context hash {0}, but no context was supplied")]
    CertificateContextMissing(String),
    #[error("certificate source hashes do not match context source hashes")]
    CertificateSourceHashesMismatch,
    #[error("algorithm lineage extra uses reserved certificate field: {0}")]
    AlgorithmLineageExtraReservedField(String),
    #[error("state legislative audit requires an explicit legal profile")]
    MissingStateLegislativeProfile,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlgorithmLineage {
    pub producer_crate: String,
    pub producer_version: String,
    pub method: String,
    pub parent_plan_hashes: Vec<String>,
    pub parameters_hash: String,
    pub extra: serde_json::Value,
}

impl AlgorithmLineage {
    pub fn new(
        producer_crate: impl Into<String>,
        producer_version: impl Into<String>,
        method: impl Into<String>,
        parent_plan_hashes: Vec<String>,
        extra: serde_json::Value,
    ) -> Result<Self, AuditError> {
        let lineage = Self {
            producer_crate: producer_crate.into(),
            producer_version: producer_version.into(),
            method: method.into(),
            parent_plan_hashes,
            parameters_hash: canonical_sha256(&extra).map_err(AuditError::from)?,
            extra,
        };
        lineage.validate_extra()?;
        Ok(lineage)
    }

    pub fn validate_extra(&self) -> Result<(), AuditError> {
        let Some(extra) = self.extra.as_object() else {
            return Ok(());
        };
        const RESERVED_CERTIFICATE_FIELDS: &[&str] = &[
            "schema_version",
            "certificate_id",
            "generated_at_utc",
            "content_hash",
            "plan_hash",
            "plan_schema_version",
            "context_hash",
            "legal_profile_hash",
            "legal_profile",
            "source_hashes",
            "runtime",
            "algorithm_lineage",
            "result",
            "checks",
            "warnings",
        ];
        for field in RESERVED_CERTIFICATE_FIELDS {
            if extra.contains_key(*field) {
                return Err(AuditError::AlgorithmLineageExtraReservedField(
                    (*field).to_string(),
                ));
            }
        }
        Ok(())
    }
}
