use std::path::PathBuf;

fn main() {
    let output = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("src")
        .join("bindings")
        .join("generated.ts");

    pi_switch_lib::export_bindings(&output).expect("failed to export TypeScript bindings");
    println!("exported bindings to {}", output.display());
}
