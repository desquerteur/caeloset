use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let ui = QmlModule::new("io.github.desquerteur.caeloset").qml_file("qml/main.qml");
    CxxQtBuilder::new_qml_module(ui)
        .qt_module("Quick")
        .files(["src/bridge.rs"])
        .build();
}
