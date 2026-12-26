import QtQuick
import QtTest

TestCase {
    name: "SettingsShell"
    when: windowShown
    property var app: null

    function initTestCase() {
        const component = Qt.createComponent(Qt.resolvedUrl("main.qml"))
        compare(component.status, Component.Ready, component.errorString())
        app = component.createObject(null)
        verify(app !== null)
        app.requestActivate()
        tryCompare(app, "active", true)
    }

    function cleanupTestCase() {
        if (app) app.destroy()
    }

    function visibleText(item, text) {
        if (!item.visible) return false
        if (item.text === text) return true
        for (const child of item.children) {
            if (visibleText(child, text)) return true
        }
        return false
    }

    function test_deviceSummary() {
        app.choose("system")
        tryVerify(() => visibleText(app.contentItem, "Fixture Linux"))
        verify(visibleText(app.contentItem, "Example CPU"))
        verify(visibleText(app.contentItem, app.lang === "de" ? "8,0 GiB" : "8.0 GiB"))
        verify(visibleText(app.contentItem, app.trText.unavailable))
    }

    function test_developmentBuild() {
        app.choose("updates")
        tryVerify(() => visibleText(app.contentItem, app.trText.updateStates.unsupported))
        verify(!visibleText(app.contentItem, app.trText.checkUpdates))
        app.choose("system")
    }

    function test_downloadConsent() {
        const mock = findChild(app, "mockProbe")
        verify(mock !== null)
        mock.revision = "0.1.0-preview.1"
        app.choose("updates")
        const offer = JSON.stringify({state: "available", version: "0.1.0-preview.2",
                                      size: 1048576, en: "Fixture", de: "Beispiel"})
        mock.updateinfo = offer
        tryVerify(() => visibleText(app.contentItem, app.trText.downloadUpdate))
        compare(mock.downloads, 0)
        const button = (root, label) => {
            if (!root.visible) return null
            if (root.text === label && typeof root.clicked === "function") return root
            for (const child of root.children) {
                const match = button(child, label)
                if (match) return match
            }
            return null
        }
        button(app.contentItem, app.trText.dismissUpdate).clicked()
        compare(mock.downloads, 0)
        compare(mock.updateinfo, "")
        mock.updateinfo = offer
        button(app.contentItem, app.trText.downloadUpdate).clicked()
        compare(mock.downloads, 1)
        tryVerify(() => visibleText(app.contentItem, app.trText.updateStates.staged))
        verify(!visibleText(app.contentItem, app.trText.downloadUpdate))
        button(app.contentItem, app.trText.discardUpdate).clicked()
        compare(mock.updateinfo, "")
        mock.revision = ""
        app.choose("system")
    }

    function test_soundSnapshot() {
        app.choose("sound")
        tryVerify(() => visibleText(app.contentItem, "Virtual A"))
        verify(visibleText(app.contentItem, app.trText.defaultDevice + " · 68%"))
        verify(visibleText(app.contentItem, app.trText.noneDetected))
        verify(visibleText(app.contentItem, "Playback A"))
        verify(visibleText(app.contentItem, "42% · " + app.trText.muted))
        verify(!visibleText(app.contentItem, app.trText.audioError))
        app.choose("system")
    }

    function test_failureMessage() {
        app.choose("system")
        tryVerify(() => visibleText(app.contentItem, app.trText.error))
        verify(app.state.detail.startsWith("fixture-"))
        verify(!visibleText(app.contentItem, app.state.detail))
    }

    function test_navigation_data() {
        return [{tag: "wide", width: 1100}, {tag: "drawer", width: 360}]
    }

    function test_navigation(data) {
        app.width = data.width
        app.choose("system")
        tryCompare(app, "compact", data.width < 960)
        keyClick(Qt.Key_F, Qt.ControlModifier)
        tryVerify(() => app.activeFocusItem !== null &&
                         app.activeFocusItem.Accessible.name === app.trText.search)
        for (const key of [Qt.Key_D, Qt.Key_R, Qt.Key_I, Qt.Key_V]) keyClick(key)
        tryVerify(() => app.query.toLowerCase() === "driv")
        compare(app.results.length, 1)
        keyClick(Qt.Key_Return)
        tryVerify(() => app.page.id === "drivers")
        compare(app.query, "")
        verify(visibleText(app.contentItem, app.trText.planned))
        verify(visibleText(app.contentItem, app.page[app.lang][0]))
    }
}
