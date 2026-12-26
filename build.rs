#[path = "tools/foley.rs"]
mod foley;

fn main() {
    println!("cargo:rerun-if-changed=tools/foley.rs");
    foley::render(&std::path::PathBuf::from(
        std::env::var_os("OUT_DIR").unwrap(),
    ));
}
