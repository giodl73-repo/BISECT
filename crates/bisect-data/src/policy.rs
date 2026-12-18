/// Location policy database — loads and queries BISECT/data/location_policy.json.
///
/// The JSON is embedded directly in the binary at compile time so `BISECT policy`
/// works without any external files.
///
/// Override with BISECT_LOCATION_POLICY env var (BISECT_STATE_POLICY accepted for
/// backward compatibility).

/// Embedded fallback — compiled into the binary.
static EMBEDDED_POLICY: &str = include_str!("../../../data/location_policy.json");

/// Re-export LocationRegistry so callers can use `crate::policy::LocationRegistry`.
pub use crate::registry::LocationRegistry;

pub fn load_policy() -> serde_json::Value {
    // Primary env var
    if let Ok(path) = std::env::var("BISECT_LOCATION_POLICY") {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str(&content) {
                return v;
            }
            eprintln!(
                "WARNING: BISECT_LOCATION_POLICY={path} could not be parsed; \
                 falling back to embedded policy."
            );
        } else {
            eprintln!(
                "WARNING: BISECT_LOCATION_POLICY={path} could not be read; \
                 falling back to embedded policy."
            );
        }
    }
    // Backward-compat alias
    if let Ok(path) = std::env::var("BISECT_STATE_POLICY") {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str(&content) {
                return v;
            }
            eprintln!(
                "WARNING: BISECT_STATE_POLICY={path} could not be parsed; \
                 falling back to embedded policy."
            );
        } else {
            eprintln!(
                "WARNING: BISECT_STATE_POLICY={path} could not be read; \
                 falling back to embedded policy."
            );
        }
    }
    serde_json::from_str(EMBEDDED_POLICY).expect("embedded location_policy.json is valid JSON")
}

pub fn get_state_policy(policy: &serde_json::Value, state_code: &str) -> Option<serde_json::Value> {
    policy.get(state_code).cloned()
}

/// Return the subdivision term for `state_code` (e.g. "parish" for LA, "borough" for AK).
/// Falls back to "county" / "counties" when the state is not in the database.
pub fn subdivision_term(state_code: &str, plural: bool) -> String {
    let policy = load_policy();
    if let Some(state) = get_state_policy(&policy, state_code) {
        let key = if plural {
            "subdivision_term_plural"
        } else {
            "subdivision_term"
        };
        if let Some(term) = state.get(key).and_then(|v| v.as_str()) {
            return term.to_string();
        }
    }
    if plural {
        "counties".to_string()
    } else {
        "county".to_string()
    }
}

/// Resolve balance tolerance for a given chamber from state policy.
///
/// Uses state_policy.json fields: `balance_tolerance_house_pct`, `balance_tolerance_senate_pct`,
/// `balance_tolerance_congressional_pct`. Falls back to algorithm defaults (0.5% congressional,
/// 5.0% state legislative) when the state is not in the policy or the field is missing.
pub fn chamber_balance_tolerance(state_code: &str, chamber: &str) -> f64 {
    let policy = load_policy();
    if let Some(state) = get_state_policy(&policy, state_code) {
        let key = match chamber {
            "congressional" => "balance_tolerance_congressional_pct",
            "house" | "lower" | "assembly" => "balance_tolerance_house_pct",
            "senate" | "upper" => "balance_tolerance_senate_pct",
            _ => "",
        };
        if !key.is_empty() {
            if let Some(pct) = state.get(key).and_then(|v| v.as_f64()) {
                if pct > 0.0 {
                    return pct / 100.0; // policy stores in %, we use fraction
                }
            }
        }
    }
    // Fallback: constitutional standard for one-person-one-vote
    match chamber {
        "congressional" => 0.005,
        _ => 0.05,
    }
}
