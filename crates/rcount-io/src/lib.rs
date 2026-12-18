//! rcount-io: RCOUNT package directory read/write plus CSV/NIST/RI
//! importers. Split into modules, all re-exported here to preserve the
//! public API consumed by rcount-audit/district/cli.

pub(crate) use rcount_contract::{
    package_content_hash, AuditAlgorithmDecision, AuditAlgorithmRun, AuditAssertion,
    AuditAssertionKind, AuditSamplingMode, BatchKind, BatchManifest, Contest, CountStatus,
    RcountPackage, ReportingUnit, ReportingUnitKind, Selection, SelectionKind, SelectionTotal,
    StatusEvent, Summary, ATHENA_BALLOT_POLLING_METHOD_ID, MINERVA_BALLOT_POLLING_METHOD_ID,
    RCOUNT_VERSION, SOURCE_HASH_PREFIX,
};
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use serde_json::Value;
pub(crate) use sha2::{Digest, Sha256};
pub(crate) use std::collections::{BTreeMap, BTreeSet};
pub(crate) use std::fs::{self, File};
pub(crate) use std::io::{BufRead, BufReader, Write};
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use thiserror::Error;

mod docs_dirs;
mod error;
mod helpers;
mod import;
mod manifest;
mod package;
mod package_reader;

pub use docs_dirs::*;
pub use error::*;
pub(crate) use helpers::*;
pub use import::*;
pub use manifest::*;
pub use package::*;
pub use package_reader::*;

/// Native directory-backed audit package.
pub struct PackageDirectory<'a>(pub &'a Path);

impl rcount_contract::package::AuditPackageSource for PackageDirectory<'_> {
    type Error = RcountIoError;

    fn read_package(&self) -> Result<(RcountManifest, RcountPackage), Self::Error> {
        read_package_dir(self.0)
    }

    fn verify_source_index(&self) -> Result<Vec<SourceCheck>, Self::Error> {
        verify_source_index(self.0)
    }
}

/// Audit package backed by bytes admitted by the caller.
pub struct PackageFileSource<'a>(pub &'a PackageFiles);

impl rcount_contract::package::AuditPackageSource for PackageFileSource<'_> {
    type Error = RcountIoError;

    fn read_package(&self) -> Result<(RcountManifest, RcountPackage), Self::Error> {
        read_package_files(self.0)
    }

    fn verify_source_index(&self) -> Result<Vec<SourceCheck>, Self::Error> {
        verify_source_files(self.0)
    }
}

#[cfg(test)]
mod tests;
