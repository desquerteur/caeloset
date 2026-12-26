use cxx_qt::{CxxQtType, Threading};
use caeloset_core::preview::check::Update;
use cxx_qt_lib::QString;
use std::pin::Pin;

#[cfg(all(test, feature = "audio"))]
mod tests {
    use super::ffi;
    use serde_json::Value;

    #[test]
    #[ignore = "requires an isolated local Pulse socket with two virtual sinks and two clients"]
    fn virtual_inventory() {
        assert_eq!(std::env::var("CAELOSET_AUDIO_FIXTURE").as_deref(), Ok("1"));
        let data: Value = serde_json::from_str(&ffi::pulse_snapshot()).unwrap();
        assert_eq!(data["ready"], true);
        let outputs = data["outputs"].as_array().unwrap();
        let streams = data["streams"].as_array().unwrap();
        assert_eq!(outputs.len(), 2);
        assert!(data["inputs"].as_array().unwrap().is_empty());
        assert_eq!(outputs.iter().filter(|row| row["primary"] == true).count(), 1);
        for name in ["CaeloSetA", "CaeloSetB"] {
            assert!(outputs.iter().any(|row| row["label"] == name));
        }
        for name in ["PlayerA", "PlayerB"] {
            assert!(streams.iter().any(|row| row["label"] == name && row["level"].is_number()));
        }
    }
}

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("caeloset/pulse.h");
        fn pulse_snapshot() -> String;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, snapshot)]
        #[qproperty(bool, busy)]
        #[qproperty(bool, failed)]
        #[qproperty(QString, audio)]
        #[qproperty(bool, scanning)]
        #[qproperty(QString, updateinfo)]
        #[qproperty(bool, checking)]
        type SessionProbe = super::ProbeState;

        #[qinvokable]
        fn catalog(&self) -> QString;

        #[qinvokable]
        fn previewversion(&self) -> QString;

        #[qinvokable]
        fn checkupdates(self: Pin<&mut Self>);

        #[qinvokable]
        fn downloadupdate(self: Pin<&mut Self>);

        #[qinvokable]
        fn discardupdate(self: Pin<&mut Self>);

        #[qinvokable]
        fn sound(self: Pin<&mut Self>);

        #[qinvokable]
        fn audioenabled(&self) -> bool;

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
    audio: QString,
    scanning: bool,
    updateinfo: QString,
    checking: bool,
    update: Update,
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

    fn previewversion(&self) -> QString {
        let version = option_env!("CAELOSET_PREVIEW_REVISION")
            .map(|n| format!("0.1.0-preview.{n}"))
            .and_then(|v| caeloset_core::preview::Preview::parse(&v))
            .map(|v| v.version()).unwrap_or_default();
        QString::from(version.as_str())
    }

    fn checkupdates(self: Pin<&mut Self>) {
        self.run_update(false);
    }

    fn downloadupdate(self: Pin<&mut Self>) {
        self.run_update(true);
    }

    fn discardupdate(mut self: Pin<&mut Self>) {
        if *self.checking() { return; }
        self.as_mut().rust_mut().update = Update::Idle;
        self.set_updateinfo(QString::default());
    }

    fn run_update(mut self: Pin<&mut Self>, download: bool) {
        if *self.checking() || self.smoke() { return; }
        let version = self.previewversion().to_string();
        if version.is_empty() { return; }
        if download && !matches!(&self.rust().update, Update::Available(_)) { return; }
        let previous = std::mem::take(&mut self.as_mut().rust_mut().update);
        self.as_mut().set_checking(true);
        let gui = self.qt_thread();
        let launch = std::thread::Builder::new().name("preview-worker".into()).spawn(move || {
            let result = if download {
                previous.download(&version)
            } else {
                drop(previous);
                Update::check(&version)
            };
            let report = result.report();
            let _ = gui.queue(move |mut probe| {
                probe.as_mut().rust_mut().update = result;
                probe.as_mut().set_updateinfo(QString::from(report.as_str()));
                probe.set_checking(false);
            });
        });
        if launch.is_err() {
            self.as_mut().set_updateinfo(QString::from(r#"{"state":"unavailable"}"#));
            self.set_checking(false);
        }
    }

    fn audioenabled(&self) -> bool {
        cfg!(feature = "audio")
    }

    fn sound(mut self: Pin<&mut Self>) {
        if !self.audioenabled() || *self.scanning() || self.smoke() { return; }
        self.as_mut().set_scanning(true);
        let gui = self.qt_thread();
        let launch = std::thread::Builder::new().name("audio-probe".into()).spawn(move || {
            let data = ffi::pulse_snapshot();
            let _ = gui.queue(move |mut probe| {
                probe.as_mut().set_audio(QString::from(data.as_str()));
                probe.set_scanning(false);
            });
        });
        if launch.is_err() {
            self.as_mut().set_audio(QString::from("{}"));
            self.set_scanning(false);
        }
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
