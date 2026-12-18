use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

// Manifest embedded at compile time. Falls back to this if no override present.
const BUILTIN_MANIFEST: &str = include_str!("../../../data/manifest.json");

// ---------------------------------------------------------------------------
// Manifest types
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Manifest {
    pub version: String,
    pub github_repo: String,
    pub releases: Releases,
    pub local_data_dir: String,
    pub local_outputs_dir: String,
    pub states: HashMap<String, StateManifest>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Releases {
    pub data_inputs: String,
    pub outputs_v3: String,
    pub outputs_v4: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct StateManifest {
    pub name: String,
    pub fips: String,
    pub districts: HashMap<String, usize>,
    pub tiger: HashMap<String, String>,
    pub pl94171: HashMap<String, String>,
}

pub fn load_manifest() -> Result<Manifest, String> {
    // Priority: BISECT_MANIFEST env > ~/.config/BISECT/manifest.json > builtin
    if let Ok(path) = std::env::var("BISECT_MANIFEST") {
        let content =
            std::fs::read_to_string(&path).map_err(|e| format!("BISECT_MANIFEST={path}: {e}"))?;
        return serde_json::from_str(&content).map_err(|e| format!("manifest parse error: {e}"));
    }

    // Check ~/.config/BISECT/manifest.json
    if let Some(home) = dirs_next_home() {
        let local = home.join(".config").join("bisect").join("manifest.json");
        if local.exists() {
            let content = std::fs::read_to_string(&local)
                .map_err(|e| format!("local manifest read error: {e}"))?;
            return serde_json::from_str(&content)
                .map_err(|e| format!("local manifest parse error: {e}"));
        }
    }

    serde_json::from_str(BUILTIN_MANIFEST).map_err(|e| format!("builtin manifest parse error: {e}"))
}

fn dirs_next_home() -> Option<PathBuf> {
    std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()
        .map(PathBuf::from)
}
