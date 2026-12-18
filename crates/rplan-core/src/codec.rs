//! String codecs and wire-version conversion for the RPLAN and RCTX contracts.

use crate::{
    CanonicalOrder, DistrictPlan, PlanUnitIndex, RplanContext, UnitKind,
    DISTRICT_PLAN_SCHEMA_VERSION,
};
use crate::{RplanDocument, RplanMetadataV02, RplanProvenance};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

pub const RPLAN_V02: &str = "0.2";

#[derive(Debug, Error)]
pub enum RplanIoError {
    #[error("unsupported RPLAN version: {0}")]
    UnsupportedVersion(String),
    #[error("invalid v0.1 metadata year: {0}")]
    InvalidYear(String),
    #[error("v0.1 district id {district_id} is outside 1..={k}")]
    InvalidV01DistrictId { district_id: usize, k: usize },
    #[error("context_hash mismatch: declared {declared}, computed {computed}")]
    ContextHashMismatch { declared: String, computed: String },
    #[error("core error: {0}")]
    Core(#[from] crate::RplanCoreError),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Deserialize)]
struct RplanV01 {
    rplan_version: String,
    metadata: RplanMetadataV01,
    assignments: BTreeMap<String, usize>,
    geometry: Option<Value>,
}

#[derive(Debug, Clone, Deserialize)]
struct RplanMetadataV01 {
    label: String,
    state_code: String,
    year: String,
    chamber: String,
    num_districts: usize,
    created_at: String,
    source_manifest: Option<Value>,
}

pub fn read_rplan_str(input: &str) -> Result<RplanDocument, RplanIoError> {
    let raw: Value = serde_json::from_str(input)?;
    let version = raw
        .get("rplan_version")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match version {
        "0.2" => {
            let document: RplanDocument = serde_json::from_value(raw)?;
            document.plan.validate()?;
            Ok(document)
        }
        "0.1" => {
            let document: RplanV01 = serde_json::from_value(raw)?;
            convert_v01(document)
        }
        other => Err(RplanIoError::UnsupportedVersion(other.to_string())),
    }
}

pub fn write_rplan_string(document: &RplanDocument) -> Result<String, RplanIoError> {
    document.plan.validate()?;
    Ok(serde_json::to_string_pretty(document)?)
}

pub fn read_rctx_str(input: &str) -> Result<RplanContext, RplanIoError> {
    let context: RplanContext = serde_json::from_str(input)?;
    context.validate()?;
    let computed = context.compute_context_hash()?;
    if context.context_hash != computed {
        return Err(RplanIoError::ContextHashMismatch {
            declared: context.context_hash,
            computed,
        });
    }
    Ok(context)
}

pub fn write_rctx_string(context: &RplanContext) -> Result<String, RplanIoError> {
    let mut context = context.clone();
    context.validate()?;
    context.context_hash = context.compute_context_hash()?;
    Ok(serde_json::to_string_pretty(&context)?)
}

fn convert_v01(input: RplanV01) -> Result<RplanDocument, RplanIoError> {
    if input.rplan_version != "0.1" {
        return Err(RplanIoError::UnsupportedVersion(input.rplan_version));
    }
    let year: u16 = input
        .metadata
        .year
        .parse()
        .map_err(|_| RplanIoError::InvalidYear(input.metadata.year.clone()))?;
    let unit_ids: Vec<String> = input.assignments.keys().cloned().collect();
    let mut units = PlanUnitIndex {
        unit_kind: UnitKind::Tract,
        state: Some(input.metadata.state_code.clone()),
        year: Some(year),
        canonical_order: CanonicalOrder::SortedGeoid,
        unit_ids,
        unit_universe_hash: String::new(),
        source_id: None,
    };
    units.unit_universe_hash = units.compute_unit_universe_hash()?;

    let mut assignment = Vec::with_capacity(units.unit_ids.len());
    let mut labels = BTreeSet::new();
    for unit_id in &units.unit_ids {
        let district_id = input.assignments[unit_id];
        if district_id == 0 || district_id > input.metadata.num_districts {
            return Err(RplanIoError::InvalidV01DistrictId {
                district_id,
                k: input.metadata.num_districts,
            });
        }
        labels.insert(district_id);
        assignment.push((district_id - 1) as u32);
    }

    let display_labels = if labels.is_empty() {
        (1..=input.metadata.num_districts)
            .map(|district_id| district_id.to_string())
            .collect()
    } else {
        labels
            .into_iter()
            .map(|district_id| district_id.to_string())
            .collect()
    };

    let plan = DistrictPlan {
        schema_version: DISTRICT_PLAN_SCHEMA_VERSION.to_string(),
        units,
        assignment,
        k: input.metadata.num_districts,
        display_labels,
        allow_empty_districts: false,
    };
    plan.validate()?;

    let mut extensions = BTreeMap::new();
    if let Some(source_manifest) = input.metadata.source_manifest {
        extensions.insert(
            "org.bisect.rplan-v0_1.source_manifest".to_string(),
            source_manifest,
        );
    }

    Ok(RplanDocument {
        rplan_version: RPLAN_V02.to_string(),
        plan,
        metadata: RplanMetadataV02 {
            label: input.metadata.label,
            jurisdiction: input.metadata.state_code,
            chamber: input.metadata.chamber,
            created_at: input.metadata.created_at,
            description: None,
        },
        provenance: RplanProvenance::default(),
        geometry: input.geometry,
        extensions,
    })
}
