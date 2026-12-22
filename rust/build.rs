// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
fn main() {
    let dist = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../frontend/dist");
    if !dist.join("index.html").exists() {
        panic!(
            "frontend/dist/index.html is missing — run `npm --prefix frontend run build` before building the Rust app"
        );
    }
    tauri_build::build();
}
