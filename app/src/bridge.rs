use cxx_qt::Threading;
use cxx_qt_lib::QString;
use std::pin::Pin;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, snapshot)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, failed)]
        type SessionProbe = super::ProbeState;

        #[qinvokable]
        fn catalog(&self) -> QString;

        #[qinvokable]
        fn smoke(&self) -> bool;

        #[qinvokable]
        fn search(&self, query: &QString) -> QString;

        #[qinvokable]
        fn refresh(self: Pin<&mut Self>, full: bool);
    }

    impl cxx_qt::Threading for SessionProbe {}
}

#[derive(Default)]
pub struct ProbeState {
    snapshot: QString,
    busy: bool,
    failed: bool,
}

impl ffi::SessionProbe {
    fn catalog(&self) -> QString {
        QString::from(caeloset_core::CATALOG)
    }

    fn search(&self, query: &QString) -> QString {
        QString::from(caeloset_core::search(&query.to_string()).join(",").as_str())
    }

    fn smoke(&self) -> bool {
        std::env::var("CAELOSET_STARTUP_CHECK").as_deref() == Ok("1")
            && std::env::var("QT_QPA_PLATFORM").as_deref() == Ok("offscreen")
    }

    fn refresh(mut self: Pin<&mut Self>, full: bool) {
        if *self.busy() { return; }
        self.as_mut().set_busy(true);
        let gui = self.qt_thread();
        let isolated = self.smoke();
        let launch = std::thread::Builder::new().name("session-probe".into()).spawn(move || {
            let result = std::panic::catch_unwind(|| {
                if isolated {
                    // The offscreen check never queries D-Bus, processes, sysfs or the user's palette.
                    match std::env::var("CAELOSET_PREFERENCE_CHECK").as_deref() {
                        Ok("save") => r#"{"isolated":true,"shell":false,"fixture":"save"}"#,
                        Ok("load") => r#"{"isolated":true,"shell":false,"fixture":"load"}"#,
                        _ => r#"{"isolated":true,"shell":false}"#,
                    }.to_owned()
                } else {
                    caeloset_core::inspect(full)
                }
            });
            let _ = gui.queue(move |mut probe| {
                probe.as_mut().set_failed(result.is_err());
                if let Ok(data) = result {
                    probe.as_mut().set_snapshot(QString::from(data.as_str()));
                }
                probe.set_busy(false);
            });
        });
        if launch.is_err() {
            eprintln!("caeloset: probe.worker_unavailable");
            self.as_mut().set_failed(true);
            self.set_busy(false);
        }
    }
}
