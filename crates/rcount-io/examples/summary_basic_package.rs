use rcount_core::{synthetic_summary_basic_package, verify_jurisdiction_total, verify_package};
use rcount_io::{
    default_summary_basic_docs_dir, read_package_dir, synthetic_summary_basic_manifest,
    write_package_dir,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let package = synthetic_summary_basic_package();
    let manifest = synthetic_summary_basic_manifest(&package)?;
    let dir = default_summary_basic_docs_dir();
    write_package_dir(&dir, &manifest, &package)?;
    let (_, decoded_package) = read_package_dir(&dir)?;
    verify_package(&decoded_package)?;
    verify_jurisdiction_total(
        "syn-2024-mayor",
        "syn:jurisdiction:SYN",
        &decoded_package.summaries,
    )?;
    println!("wrote {}", dir.display());
    Ok(())
}
