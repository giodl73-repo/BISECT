//! Shared plan document types used by the parser and audit.

use super::DistrictPlan;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RplanDocument {
    pub rplan_version: String,
    pub plan: DistrictPlan,
    pub metadata: RplanMetadataV02,
    pub provenance: RplanProvenance,
    pub geometry: Option<Value>,
    pub extensions: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RplanMetadataV02 {
    pub label: String,
    pub jurisdiction: String,
    pub chamber: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct RplanProvenance {
    #[serde(default)]
    pub producer: BTreeMap<String, Value>,
    #[serde(default)]
    pub source_hashes: BTreeMap<String, String>,
    #[serde(default)]
    pub conversion_lineage: Vec<Value>,
}
