use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let ui = QmlModule::new("io.github.desquerteur.caeloset").qml_file("qml/main.qml");
    CxxQtBuilder::new_qml_module(ui)
        .qt_module("Quick")
        .crate_include_root(Some("src".into()))
        .cpp_file("src/pulse.cpp")
        .files(["src/bridge.rs"])
        .build();
    println!("cargo:rustc-link-lib=dylib=pulse");
    println!("cargo:rerun-if-changed=src/pulse.cpp");
    println!("cargo:rerun-if-changed=src/pulse.h");
}
