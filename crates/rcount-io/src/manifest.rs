use crate::*;

pub use rcount_contract::package::{
    CreatedBy, Election, Jurisdiction, PackageHashes, RcountManifest, SourceCheck, SourceEntry,
    SourceIndex,
};

pub fn synthetic_summary_basic_manifest(
    package: &RcountPackage,
) -> Result<RcountManifest, RcountIoError> {
    synthetic_manifest(package, "canvassed")
}

pub fn synthetic_canvass_correction_manifest(
    package: &RcountPackage,
) -> Result<RcountManifest, RcountIoError> {
    synthetic_manifest(package, "canvassed")
}

pub(crate) fn synthetic_manifest(
    package: &RcountPackage,
    status: &str,
) -> Result<RcountManifest, RcountIoError> {
    Ok(RcountManifest {
        rcount_version: RCOUNT_VERSION.to_string(),
        jurisdiction: Jurisdiction {
            country: "US".to_string(),
            state: "SYN".to_string(),
            county: "SYN-COUNTY-1".to_string(),
        },
        election: Election {
            date: "2024-11-05".to_string(),
            election_type: "general".to_string(),
            scope: "synthetic-county".to_string(),
        },
        status: status.to_string(),
        hash_algorithm: "sha256".to_string(),
        content_hash: package_content_hash(package)?,
        created_by: CreatedBy {
            tool: "rcount-io-example".to_string(),
            version: RCOUNT_VERSION.to_string(),
        },
    })
}
