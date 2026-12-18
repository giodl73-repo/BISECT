//! Compatibility imports for the RPLAN and RCTX string codecs.

pub use rplan_core::{
    read_rctx_str, read_rplan_str, write_rctx_string, write_rplan_string, RplanDocument,
    RplanIoError, RplanMetadataV02, RplanProvenance, RPLAN_V02,
};

#[cfg(test)]
mod tests {
    use super::*;
    use rplan_core::{
        CanonicalOrder, EdgeKind, EdgeSemantics, PlanUnitIndex, RplanContext, SourceHashes,
        UnitEdge, UnitGraph, UnitKind, RCTX_VERSION,
    };

    #[test]
    fn reads_v02_plan() {
        let json = r#"{
          "rplan_version": "0.2",
          "plan": {
            "schema_version": "district-plan-v1",
            "units": {
              "unit_kind": "tract",
              "state": "WA",
              "year": 2020,
              "canonical_order": "explicit-unit-ids",
              "unit_ids": ["53001000100", "53001000200"],
              "unit_universe_hash": "sha256:test"
            },
            "assignment": [0, 1],
            "k": 2,
            "display_labels": ["1", "2"],
            "allow_empty_districts": false
          },
          "metadata": {
            "label": "wa_test",
            "jurisdiction": "WA",
            "chamber": "congressional",
            "created_at": "2026-05-10T00:00:00Z"
          },
          "provenance": {},
          "geometry": null,
          "extensions": {}
        }"#;
        let document = read_rplan_str(json).unwrap();
        assert_eq!(document.rplan_version, "0.2");
        assert_eq!(document.plan.assignment, vec![0, 1]);
    }

    #[test]
    fn converts_v01_to_v02_internal_ids() {
        let json = r#"{
          "rplan_version": "0.1",
          "metadata": {
            "label": "wa_test",
            "state_fips": "53",
            "state_code": "WA",
            "year": "2020",
            "chamber": "congressional",
            "num_districts": 2,
            "population_source": "total",
            "balance_tolerance_pct": 0.5,
            "created_at": "2026-04-26T00:00:00Z",
            "created_by": "test"
          },
          "assignments": {
            "53001000200": 2,
            "53001000100": 1
          },
          "geometry": null
        }"#;
        let document = read_rplan_str(json).unwrap();
        assert_eq!(document.rplan_version, "0.2");
        assert_eq!(
            document.plan.units.unit_ids,
            vec!["53001000100", "53001000200"]
        );
        assert_eq!(document.plan.assignment, vec![0, 1]);
        assert_eq!(document.plan.display_labels, vec!["1", "2"]);
    }

    #[test]
    fn preserves_v01_source_manifest_as_extension() {
        let json = r#"{
          "rplan_version": "0.1",
          "metadata": {
            "label": "wa_test",
            "state_fips": "53",
            "state_code": "WA",
            "year": "2020",
            "chamber": "congressional",
            "num_districts": 1,
            "population_source": "total",
            "balance_tolerance_pct": 0.5,
            "created_at": "2026-04-26T00:00:00Z",
            "created_by": "test",
            "source_manifest": {"manifest_version": "test-v1"}
          },
          "assignments": {
            "53001000100": 1
          },
          "geometry": null
        }"#;
        let document = read_rplan_str(json).unwrap();
        assert_eq!(
            document.extensions["org.bisect.rplan-v0_1.source_manifest"]["manifest_version"],
            "test-v1"
        );
    }

    #[test]
    fn round_trips_path_context() {
        let mut units = PlanUnitIndex {
            unit_kind: UnitKind::Tract,
            state: Some("WA".to_string()),
            year: Some(2020),
            canonical_order: CanonicalOrder::ExplicitUnitIds,
            unit_ids: vec![
                "53001000100".to_string(),
                "53001000200".to_string(),
                "53001000300".to_string(),
                "53001000400".to_string(),
                "53001000500".to_string(),
            ],
            unit_universe_hash: String::new(),
            source_id: None,
        };
        units.unit_universe_hash = units.compute_unit_universe_hash().unwrap();
        let context = RplanContext {
            rctx_version: RCTX_VERSION.to_string(),
            context_hash: String::new(),
            units,
            graph: Some(UnitGraph {
                edge_semantics: EdgeSemantics::Undirected,
                adjacency: vec![
                    vec![UnitEdge {
                        to: 1,
                        kind: EdgeKind::Boundary,
                        weight: None,
                    }],
                    vec![
                        UnitEdge {
                            to: 0,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                        UnitEdge {
                            to: 2,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                    ],
                    vec![
                        UnitEdge {
                            to: 1,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                        UnitEdge {
                            to: 3,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                    ],
                    vec![
                        UnitEdge {
                            to: 2,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                        UnitEdge {
                            to: 4,
                            kind: EdgeKind::Boundary,
                            weight: None,
                        },
                    ],
                    vec![UnitEdge {
                        to: 3,
                        kind: EdgeKind::Boundary,
                        weight: None,
                    }],
                ],
            }),
            populations: Some(vec![100, 100, 100, 100, 100]),
            subdivisions: None,
            demographics: None,
            geometry: None,
            source_hashes: SourceHashes::default(),
        };
        let json = write_rctx_string(&context).unwrap();
        let decoded = read_rctx_str(&json).unwrap();
        assert_eq!(decoded.populations.unwrap(), vec![100, 100, 100, 100, 100]);
    }

    #[test]
    fn round_trips_path_context_fixture() {
        let fixture = include_str!("fixtures/path5.rctx");
        let context = read_rctx_str(fixture).unwrap();
        let json = write_rctx_string(&context).unwrap();
        let decoded = read_rctx_str(&json).unwrap();
        assert_eq!(decoded.units.unit_ids.len(), 5);
        assert_eq!(decoded.graph.unwrap().adjacency.len(), 5);
    }

    #[test]
    fn rejects_stale_context_hash() {
        let fixture = include_str!("fixtures/path5.rctx").replace(
            "51020b03156366231a546028d34c4439ad9f14a716ccbf55fd62c2ea150d843f",
            "0000",
        );
        assert!(matches!(
            read_rctx_str(&fixture),
            Err(RplanIoError::ContextHashMismatch { .. })
        ));
    }
}
