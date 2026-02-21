fn main() {
    prost_build::Config::new()
        .compile_protos(
            &[
                "proto/zmk/studio.proto",
                "proto/zmk/meta.proto",
                "proto/zmk/core.proto",
                "proto/zmk/behaviors.proto",
                "proto/zmk/keymap.proto",
            ],
            &["proto/zmk/"],
        )
        .expect("Failed to compile protobuf files");

    tauri_build::build()
}
