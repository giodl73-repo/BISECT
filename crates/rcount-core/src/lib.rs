//! RCOUNT core: canonical count-ledger types, hashing, verification,
//! and synthetic fixtures. Split from a single 5.3k-line lib.rs into
//! cohesive modules, all re-exported here to preserve the public API.

pub(crate) use rayon::prelude::*;
pub(crate) use sha2::{Digest, Sha256};
pub(crate) use std::collections::{BTreeMap, BTreeSet};

pub const FILE_HASH_PREFIX: &[u8] = b"RCOUNT_FILE_V1\0";
pub const EVENT_HASH_PREFIX: &[u8] = b"RCOUNT_EVENT_V1\0";
pub const PROOF_HASH_PREFIX: &[u8] = b"RCOUNT_PROOF_V1\0";
pub const RLA_MANIFEST_HASH_PREFIX: &[u8] = b"RCOUNT_RLA_MANIFEST_V1\0";
pub const RLA_SAMPLE_PREFIX: &[u8] = b"RCOUNT_RLA_SAMPLE_V1\0";
pub const RLA_SAMPLING_ALGORITHM_ID: &str = "rcount-sha256-modulo-v1";
pub const COLORADO_RLA_METHOD_ID: &str = "colorado-rule-25-comparison-v1";
pub const CALIFORNIA_RLA_METHOD_ID: &str = "california-public-rla-v1";
pub const CALIFORNIA_BALLOT_MANIFEST_FORMAT_ID: &str =
    "ca-post-election-rla-ballot-manifest-2019-10-15";
pub const SHANGRLA_ASSORTER_METHOD_ID: &str = "shangrla-assorter-v1";
pub const SYN_RCTX_L0_PACKAGE_HASH: &str =
    "sha256:bf552e9d9753d3376155ca9c4b21db6b1930e37919a58bcb9096cd563653d532";
pub const SYN_RCTX_L0_CONTEXT_HASH: &str =
    "sha256:b11f1eabcaf33e2d2691ddbe498c650830cffb9b0fb62820292d4ca0166c0bb7";
pub const SYN_RCTX_L0_CROSSWALK_HASH: &str =
    "sha256:906054d087e8c006047448c821d79e75a81bb1bbeb1d9349ab7b5d025029d9bb";
pub const SYN_RHIST_L2_PACKAGE_HASH: &str =
    "sha256:2c391099d7b61ba0c27fd231376391aadec81de62a387e291a043ed18d69db0b";

/// The standard RCOUNT ledger validation implementation.
pub struct StandardLedgerValidator;

impl rcount_contract::package::LedgerValidator for StandardLedgerValidator {
    fn verify_package(
        &self,
        package: &RcountPackage,
    ) -> Result<VerificationReport, RcountCoreError> {
        verify_package(package)
    }

    fn verify_jurisdiction_total(
        &self,
        contest_id: &str,
        reporting_unit_id: &str,
        summaries: &[Summary],
    ) -> Result<Vec<EquationPass>, RcountCoreError> {
        verify_jurisdiction_total(contest_id, reporting_unit_id, summaries)
    }

    fn verify_canvass_correction_event(
        &self,
        package: &RcountPackage,
    ) -> Result<EquationPass, RcountCoreError> {
        verify_canvass_correction_event(package)
    }

    fn verify_lineage_conservation(
        &self,
        package: &RcountPackage,
    ) -> Result<Vec<EquationPass>, RcountCoreError> {
        verify_lineage_conservation(package)
    }
}

mod fixtures;
mod validation;
mod verify;
mod verify_audit;

pub use fixtures::*;
pub use rcount_contract::*;
pub(crate) use validation::*;
pub use verify::*;
pub use verify_audit::*;

#[cfg(test)]
mod tests;
