// L0: smc-percentile search mode parses correctly.
#[test]
fn smc_percentile_search_mode_parses() {
    use crate::args::SearchMode;
    use clap::ValueEnum;
    let parsed = SearchMode::from_str("smc-percentile", true)
        .expect("'smc-percentile' must be a valid SearchMode");
    assert_eq!(
        parsed,
        SearchMode::SmcPercentile,
        "parsed SearchMode must be SmcPercentile"
    );
}
