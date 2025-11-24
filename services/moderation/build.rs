use std::path::PathBuf;

fn main() {
    // 計算專案根目錄（workspace root）
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    // proto 檔的實際位置
    let proto_file = manifest_dir.join("../../proto/moderation.proto");
    let proto_dir = proto_file.parent().unwrap();

    tonic_build::configure()
        .build_server(true)
        .compile(
            &[proto_file.to_str().unwrap()],
            &[proto_dir.to_str().unwrap()],
        )
        .expect("Failed to compile proto");

    println!("cargo:rerun-if-changed={}", proto_file.display());
}
