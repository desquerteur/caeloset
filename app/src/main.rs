mod bridge;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::process::ExitCode;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

fn main() -> ExitCode {
    if rustix::process::geteuid().is_root() || rustix::process::getuid().is_root() {
        eprintln!("caeloset: ui.root_refused");
        return ExitCode::FAILURE;
    }
    let mut application = QGuiApplication::new();
    let Some(mut app) = application.as_mut() else { return ExitCode::FAILURE };
    app.as_mut().set_organization_name(&QString::from("desquerteur"));
    app.as_mut().set_application_name(&QString::from(env!("CARGO_PKG_NAME")));
    let mut engine = QQmlApplicationEngine::new();
    let Some(mut ui) = engine.as_mut() else { return ExitCode::FAILURE };
    let failed = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&failed);
    let _guard = ui.as_mut().on_object_creation_failed(move |_, _| {
        flag.store(true, Ordering::Relaxed);
    });
    ui.load(&QUrl::from("qrc:/qt/qml/io/github/desquerteur/caeloset/qml/main.qml"));
    if failed.load(Ordering::Relaxed) {
        eprintln!("caeloset: ui.load_failed");
        return ExitCode::FAILURE;
    }
    ExitCode::from(app.exec() as u8)
}
