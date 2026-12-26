use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let ui = QmlModule::new("io.github.desquerteur.caeloset").qml_file("qml/main.qml");
    let audio = std::env::var_os("CARGO_FEATURE_AUDIO").is_some();
    let adapter = if audio { "src/pulse.cpp" } else { "src/no_audio.cpp" };
    CxxQtBuilder::new_qml_module(ui)
        .qt_module("Quick")
        .crate_include_root(Some("src".into()))
        .cpp_file(adapter)
        .files(["src/bridge.rs"])
        .build();
    if audio {
        println!("cargo:rustc-link-lib=dylib=pulse");
    }
    println!("cargo:rerun-if-changed={adapter}");
    println!("cargo:rerun-if-changed=src/pulse.h");
}
