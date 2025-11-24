fn main() {
    tonic_build::configure()
        .build_client(true)
        .build_server(false)
        .compile(&["../../proto/moderation.proto"], &["../../proto"])
        .expect("Failed to compile proto");
}
