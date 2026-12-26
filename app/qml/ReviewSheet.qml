// Deliberately absent from main.qml, the app build and the preview package.
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts

Popup {
    id: sheet
    required property var route
    required property var session
    required property var clock
    property bool german: false
    property bool dark: false
    property var shown: null
    property string phase: "ready"
    readonly property color ink: dark ? "#ECECF7" : "#1C1D2A"
    signal prepareRequested(var message)
    signal confirmationRequested(var message)
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    padding: 16
    width: Math.min(480, parent.width - 32)
    height: Math.min(parent.height - 32, body.implicitHeight + 32)
    anchors.centerIn: parent
    background: Rectangle { radius: 20; color: sheet.dark ? "#21222D" : "#FFFFFF" }

    function refresh() {
        phase = session ? session.status() : "cancelled"
        if (phase !== "review") shown = null
        if (phase !== "authorizing" && phase !== "review") close()
    }

    function start() {
        if (phase !== "ready" || !opened) return
        const message = session ? session.begin(route, clock()) : null
        refresh()
        if (message) prepareRequested(message)
    }

    // Only the adapter supplies transport provenance, separately from the reply.
    function receive(source, reply) {
        if (!session || !opened) { cancel(); return }
        session.tick(route, clock())
        shown = session.prepared(source, reply, clock())
        refresh()
        if (shown) dismiss.forceActiveFocus()
    }

    function cancel() {
        if (session) session.cancel()
        refresh()
    }

    function serviceLost() {
        if (session) session.lost()
        refresh()
    }

    function checkLifetime() {
        if (session) session.tick(route, clock())
        refresh()
    }

    function confirm() {
        if (phase !== "review" || !opened || !shown) return
        const message = session.decide(route, shown, true, clock())
        if (!message) { refresh(); return }
        phase = "confirmationRequested"
        shown = null
        confirmationRequested(message)
        close()
    }

    onOpened: dismiss.forceActiveFocus()
    onAboutToHide: {
        if (phase === "ready" || phase === "authorizing" || phase === "review") {
            if (session) session.cancel()
            phase = "cancelled"
            shown = null
        }
    }
    Component.onDestruction: {
        if (session && (phase === "ready" || phase === "authorizing" || phase === "review")) session.cancel()
    }
    Timer {
        interval: 250
        repeat: true
        running: sheet.visible && (sheet.phase === "authorizing" || sheet.phase === "review")
        onTriggered: sheet.checkLifetime()
    }

    contentItem: ColumnLayout {
        id: body
        spacing: 12
        Label {
            Layout.fillWidth: true
            color: sheet.ink
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            font.pixelSize: 22
            text: sheet.german ? "Test: Update prüfen" : "Test: review update"
        }
        ScrollView {
            id: details
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.preferredHeight: summary.implicitHeight
            contentWidth: availableWidth
            clip: true
            Label {
                id: summary
                width: details.availableWidth
                color: sheet.ink
                textFormat: Text.PlainText
                wrapMode: Text.WrapAnywhere
                font.pixelSize: 14
                lineHeight: 1.35
                text: sheet.shown
                    ? sheet.shown.name + " · " + sheet.shown.arch + "\n"
                      + sheet.shown.previous + " → " + sheet.shown.target + "\n"
                      + (sheet.german ? "Entfernungen: 0" : "Removals: 0")
                      + "\nSHA-256\n" + sheet.shown.sha256
                    : sheet.phase === "authorizing"
                      ? (sheet.german ? "Berechtigung wird geprüft …" : "Checking permission …")
                      : (sheet.german ? "Simulation ohne Installation." : "Simulation only. Nothing will be installed.")
            }
        }
        Button {
            id: dismiss
            objectName: "cancelReview"
            Layout.fillWidth: true
            Layout.minimumHeight: 44
            text: sheet.german ? "Abbrechen" : "Cancel"
            onClicked: sheet.cancel()
        }
        Button {
            objectName: "requestReview"
            Layout.fillWidth: true
            Layout.minimumHeight: 44
            visible: sheet.phase === "ready"
            text: sheet.german ? "Berechtigung prüfen" : "Check permission"
            onClicked: sheet.start()
        }
        Button {
            objectName: "confirmReview"
            Layout.fillWidth: true
            Layout.minimumHeight: 44
            visible: sheet.phase === "review"
            enabled: visible && !!sheet.shown
            text: sheet.german ? "Testupdate bestätigen" : "Confirm test update"
            onClicked: sheet.confirm()
        }
    }
}
