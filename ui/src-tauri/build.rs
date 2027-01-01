fn main() {
    println!("cargo:rerun-if-changed=../../brand.json");
    tauri_build::build();
}
