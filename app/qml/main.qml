import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import QtCore
import io.github.desquerteur.caeloset

ApplicationWindow {
    id: win
    visible: true
    width: 1100
    height: 760
    minimumWidth: 360
    minimumHeight: 480
    title: book.name
    color: base
    font.pixelSize: 14
    readonly property var book: JSON.parse(probe.catalog())
    readonly property string lang: prefs.language === "de" ? "de" : "en"
    readonly property var trText: book[lang]
    readonly property bool compact: width < 960
    readonly property int gutter: width < 480 ? 16 : compact ? 20 : 28
    readonly property int rail: width >= 1200 ? 264 : 240
    property int current: 0
    property string query: ""
    readonly property var page: book.sections[current]
    readonly property var results: probe.search(query).split(",").filter(id => id.length > 0)
    property var state: ({})
    readonly property var device: state.device || ({})
    readonly property string previewVersion: probe.previewversion()
    readonly property var updateData: probe.updateinfo ? JSON.parse(probe.updateinfo) : ({})
    readonly property bool hasAudio: probe.audioenabled()
    readonly property var audioData: probe.audio ? JSON.parse(probe.audio) : ({})
    property var scheme: null
    readonly property var livePalette: prefs.theme === 0 && state.shell ? scheme : null
    readonly property bool dark: prefs.theme === 2 ||
        (prefs.theme === 0 && Qt.styleHints.colorScheme === Qt.ColorScheme.Dark)
    readonly property color base: livePalette ? livePalette.background : dark ? "#14151C" : "#F7F7FC"
    readonly property color card: livePalette ? livePalette.surfaceContainer : dark ? "#21222D" : "#FFFFFF"
    readonly property color raised: livePalette ? livePalette.surfaceContainerHigh : dark ? "#2B2D3B" : "#EDEEF8"
    readonly property color ink: livePalette ? livePalette.onSurface : dark ? "#ECECF7" : "#1C1D2A"
    readonly property color sub: livePalette ? livePalette.onSurfaceVariant : dark ? "#B9BDD2" : "#505366"
    readonly property color line: livePalette ? livePalette.outline : dark ? "#9197B1" : "#75788D"
    readonly property color accent: livePalette ? livePalette.primary : dark ? "#BEC9FF" : "#384B9B"
    readonly property color onAccent: livePalette ? livePalette.onPrimary : dark ? "#1E2E69" : "#FFFFFF"
    palette.window: base
    palette.windowText: ink
    palette.text: ink
    palette.button: raised
    palette.buttonText: ink
    palette.base: card
    palette.highlight: accent
    palette.highlightedText: onAccent
    palette.placeholderText: sub

    Settings {
        id: prefs
        location: StandardPaths.writableLocation(StandardPaths.AppConfigLocation) + "/preferences.ini"
        property string language: Qt.locale().name.startsWith("de") ? "de" : "en"
        property int theme: 0
        property bool expert: false
    }

    SessionProbe {
        id: probe
        onSnapshotChanged: {
            if (!snapshot) return
            const next = JSON.parse(snapshot)
            if (!next.shell) win.scheme = null
            else if (next.colours) win.scheme = next.colours
            win.state = Object.assign({}, win.state, next)
            if (probe.smoke()) Qt.callLater(win.checkStartup)
        }
        Component.onCompleted: refresh(true)
    }
    Timer {
        interval: 10000
        repeat: true
        running: !probe.smoke() && win.visible && win.activeFocusItem !== null && prefs.theme === 0
        onTriggered: probe.refresh(false)
    }

    // The smoke harness requires a real event-loop turn after the worker responds.
    function checkStartup() {
        if (!probe.smoke()) return
        const ready = win.visible && win.width > 0 && win.height > 0 &&
                      win.page.id === "system" && heading.text === win.page[win.lang][0] &&
                      win.results.length === 18 && !probe.failed && !probe.busy &&
                      win.state.isolated === true
        win.query = "Device Manager"
        const found = win.results.indexOf("drivers") >= 0
        win.choose("drivers")
        const routed = win.page.id === "drivers" && heading.text === win.page[win.lang][0]
        let preferencesOk = true
        if (win.state.fixture === "save") {
            prefs.language = "de"
            prefs.theme = 2
            prefs.expert = true
            prefs.sync()
        }
        if (win.state.fixture === "save" || win.state.fixture === "load") {
            preferencesOk = win.lang === "de" && prefs.theme === 2 && prefs.expert &&
                            heading.text === win.page.de[0]
            if (preferencesOk) console.info("CAELOSET_PREFERENCES_OK", win.state.fixture)
        }
        if (ready && found && routed && preferencesOk) console.info("CAELOSET_STARTUP_OK")
        else console.error("CAELOSET_STARTUP_FAILED")
        Qt.quit()
    }

    function choose(id) {
        const index = book.sections.findIndex(section => section.id === id)
        if (index < 0) return
        current = index
        if (id === "sound" && win.hasAudio) probe.sound()
        query = ""
        if (drawer.opened) drawer.close()
        body.contentY = 0
        heading.forceActiveFocus()
    }
    function findSetting() {
        if (compact) drawer.open()
        else side.find()
    }
    Shortcut { sequences: [StandardKey.Find]; onActivated: win.findSetting() }
    onCompactChanged: if (!compact) drawer.close()

    component Copy: Label {
        color: win.ink
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
        lineHeight: 1.35
        Layout.fillWidth: true
    }
    component Action: Button {
        id: action
        implicitHeight: Math.max(44, implicitContentHeight + 20)
        leftPadding: 16
        rightPadding: 16
        background: Rectangle {
            radius: 8
            color: action.down ? win.accent : action.hovered ? win.card : win.raised
            border.width: action.visualFocus ? 2 : 0
            border.color: win.accent
        }
        contentItem: Label {
            text: action.text
            color: action.down ? win.onAccent : win.ink
            horizontalAlignment: Text.AlignHCenter
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.Wrap
        }
    }

    component Navigation: ColumnLayout {
        spacing: 12
        function find() { searchBox.forceActiveFocus(); searchBox.selectAll() }
        Copy { text: win.book.name; font.pixelSize: 22; font.weight: Font.DemiBold }
        TextField {
            id: searchBox
            Layout.fillWidth: true
            implicitHeight: 44
            placeholderText: win.trText.search
            Accessible.name: placeholderText
            maximumLength: 100
            text: win.query
            onTextEdited: win.query = text
            onAccepted: if (win.results.length) win.choose(win.results[0])
            Keys.onEscapePressed: win.query = ""
            Keys.onDownPressed: list.forceActiveFocus()
            background: Rectangle {
                radius: 8
                color: win.base
                border.width: searchBox.activeFocus ? 2 : 1
                border.color: searchBox.activeFocus ? win.accent : win.line
            }
        }
        Copy {
            text: win.results.length ? win.trText.searchHint : win.trText.empty
            color: win.sub
            font.pixelSize: 12
        }
        ListView {
            id: list
            Layout.fillHeight: true
            Layout.fillWidth: true
            clip: true
            spacing: 4
            model: win.results
            currentIndex: Math.max(0, win.results.indexOf(win.page.id))
            keyNavigationEnabled: true
            activeFocusOnTab: true
            Keys.onReturnPressed: if (currentItem) win.choose(currentItem.modelData)
            Keys.onEnterPressed: if (currentItem) win.choose(currentItem.modelData)
            ScrollBar.vertical: ScrollBar {}
            delegate: ItemDelegate {
                id: item
                required property string modelData
                readonly property var section: win.book.sections.find(s => s.id === modelData)
                readonly property bool selected: win.page.id === modelData
                width: list.width - 8
                implicitHeight: Math.max(48, implicitContentHeight + 20)
                leftPadding: 12
                rightPadding: 12
                text: section ? section[win.lang][0] : ""
                Accessible.name: text
                Accessible.description: ["system", "preferences"].includes(modelData)
                    || modelData === "updates" || (modelData === "sound" && win.hasAudio)
                    ? "" : win.trText.planned
                onClicked: win.choose(modelData)
                background: Rectangle {
                    radius: 8
                    color: item.selected ? win.accent : item.hovered ? win.raised : "transparent"
                    border.color: item.selected ? win.onAccent : win.accent
                    border.width: item.ListView.isCurrentItem && list.activeFocus ? 2 : 0
                }
                contentItem: Label {
                    text: item.text
                    wrapMode: Text.Wrap
                    verticalAlignment: Text.AlignVCenter
                    color: item.selected ? win.onAccent : win.ink
                    font.weight: item.selected ? Font.DemiBold : Font.Normal
                }
            }
        }
    }

    Rectangle {
        width: win.rail
        height: parent.height
        color: win.card
        visible: !win.compact
        Navigation { id: side; anchors.fill: parent; anchors.margins: 16 }
    }
    Drawer {
        id: drawer
        width: Math.min(320, win.width - 32)
        height: win.height
        interactive: win.compact
        onOpened: mobile.find()
        background: Rectangle { color: win.card }
        Navigation { id: mobile; anchors.fill: parent; anchors.margins: 16 }
    }

    component Tile: Rectangle {
        default property alias elements: stack.data
        Layout.fillWidth: true
        implicitHeight: stack.implicitHeight + 32
        radius: 12
        color: win.card
        ColumnLayout {
            id: stack
            x: 16
            y: 16
            width: parent.width - 32
            spacing: 8
        }
    }
    component Field: ColumnLayout {
        required property string caption
        required property string value
        Layout.fillWidth: true
        spacing: 4
        Copy { text: parent.caption; color: win.sub }
        Copy { text: parent.value; font.pixelSize: 16; font.weight: Font.DemiBold }
    }

    component AudioGroup: ColumnLayout {
        required property string title
        required property var rows
        required property bool playback
        Layout.fillWidth: true
        spacing: 12
        Copy { text: parent.title; font.pixelSize: 22; font.weight: Font.DemiBold }
        Copy {
            visible: parent.rows.length === 0
            text: parent.playback ? win.trText.audioEmpty : win.trText.noneDetected
            color: win.sub
        }
        Repeater {
            model: parent.rows
            delegate: Field {
                required property var modelData
                caption: modelData.label || (parent.playback ? win.trText.unknownApp : win.trText.unknown)
                value: [
                    modelData.primary ? win.trText.defaultDevice : "",
                    modelData.level >= 0 ? modelData.level + "%" : win.trText.unavailable,
                    modelData.muted ? win.trText.muted : "",
                    modelData.paused ? win.trText.paused : ""
                ].filter(part => part.length).join(" · ")
            }
        }
    }

    Flickable {
        id: body
        anchors.fill: parent
        anchors.leftMargin: win.compact ? 0 : win.rail
        clip: true
        contentWidth: width
        contentHeight: content.implicitHeight + 2 * win.gutter
        boundsBehavior: Flickable.StopAtBounds
        ScrollBar.vertical: ScrollBar {}

        ColumnLayout {
            id: content
            width: Math.min(880, body.width - 2 * win.gutter)
            x: (body.width - width) / 2
            y: win.gutter
            spacing: 16

            RowLayout {
                Layout.fillWidth: true
                Action { visible: win.compact; text: win.trText.menu; onClicked: drawer.open() }
                Copy { text: win.trText.preview; color: win.sub }
            }
            Copy {
                id: heading
                text: win.page[win.lang][0]
                font.pixelSize: 32
                font.weight: Font.DemiBold
                Accessible.name: text
            }
            Tile {
                visible: win.page.id === "system"
                Field { caption: win.trText.os; value: win.device.os || win.trText.unavailable }
                Field { caption: win.trText.cpu; value: win.device.cpu || win.trText.unavailable }
                Field {
                    caption: win.trText.memory
                    value: win.device.memoryKiB > 0
                        ? Number(win.device.memoryKiB / 1048576).toLocaleString(Qt.locale(win.lang), "f", 1) + " GiB"
                        : win.trText.unavailable
                }
                Field { caption: win.trText.kernel; value: win.device.kernel || win.trText.unavailable }
                Field { caption: win.trText.desktop; value: win.state.desktop || win.trText.unknown }
                Field { caption: win.trText.shell; value: win.state.shell ? "Caelestia" : win.trText.no }
                Field {
                    visible: prefs.expert
                    caption: win.trText.session
                    value: win.state.session || win.trText.unknown
                }
                Field {
                    visible: prefs.expert
                    caption: win.trText.services
                    value: !Array.isArray(win.state.services) ? win.trText.unavailable
                        : win.state.services.length ? win.state.services.join(", ") : win.trText.noneDetected
                }
                Field {
                    visible: prefs.expert
                    caption: win.trText.battery
                    value: win.state.battery === true ? win.trText.installed
                        : win.state.battery === false ? win.trText.no : win.trText.unavailable
                }
                Copy { visible: probe.failed; text: win.trText.error }
                Action {
                    text: probe.busy ? win.trText.working : win.trText.refresh
                    enabled: !probe.busy
                    onClicked: probe.refresh(true)
                }
            }
            Tile {
                visible: win.page.id === "updates"
                Copy { text: win.book.name; font.pixelSize: 22; font.weight: Font.DemiBold }
                Copy {
                    text: win.previewVersion ? win.trText.runningVersion + ": " + win.previewVersion
                        : win.trText.updateStates.unsupported
                }
                Copy {
                    visible: !!win.previewVersion
                    text: win.trText.previewSource
                    color: win.sub
                }
                Action {
                    visible: !!win.previewVersion
                    enabled: !probe.checking
                    text: probe.checking ? win.trText.working : win.trText.checkUpdates
                    onClicked: probe.checkupdates()
                }
                Copy {
                    visible: !probe.checking && !!win.updateData.state
                    text: win.trText.updateStates[win.updateData.state] || ""
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    visible: !probe.checking && (win.updateData.state === "available"
                        || win.updateData.state === "staged")
                    Field {
                        caption: win.trText.offeredVersion
                        value: (win.updateData.version || "") + " · "
                            + Number((win.updateData.size || 0) / 1048576).toLocaleString(Qt.locale(win.lang), "f", 1) + " MiB"
                    }
                    Copy { text: win.updateData[win.lang] || "" }
                    Action {
                        Layout.fillWidth: true
                        visible: win.updateData.state === "available"
                        text: win.trText.downloadUpdate
                        onClicked: probe.downloadupdate()
                    }
                    Action {
                        Layout.fillWidth: true
                        text: win.updateData.state === "staged" ? win.trText.discardUpdate : win.trText.dismissUpdate
                        onClicked: probe.discardupdate()
                    }
                }
            }
            Tile {
                visible: win.page.id === "sound" && win.hasAudio
                Copy {
                    text: probe.scanning ? win.trText.working
                        : win.audioData.ready ? win.trText.audioRead : win.trText.audioError
                    color: win.sub
                }
                Action {
                    text: win.trText.refresh
                    enabled: !probe.scanning
                    onClicked: probe.sound()
                }
                ColumnLayout {
                    visible: win.audioData.ready === true && !probe.scanning
                    Layout.fillWidth: true
                    spacing: 24
                    AudioGroup { title: win.trText.outputs; rows: win.audioData.outputs || []; playback: false }
                    AudioGroup { title: win.trText.inputs; rows: win.audioData.inputs || []; playback: false }
                    AudioGroup { title: win.trText.streams; rows: win.audioData.streams || []; playback: true }
                }
            }
            Tile {
                visible: win.page.id === "preferences" || win.page.id === "system"
                Copy { text: win.trText.prefs; font.pixelSize: 22; font.weight: Font.DemiBold }
                Copy { text: win.trText.language }
                ComboBox {
                    Layout.fillWidth: true
                    implicitHeight: 44
                    Accessible.name: win.trText.language
                    model: win.book.languages
                    currentIndex: win.lang === "de" ? 1 : 0
                    onActivated: index => prefs.language = index === 1 ? "de" : "en"
                }
                Copy { text: win.trText.languageHint; color: win.sub }
                Copy { text: win.trText.design }
                ComboBox {
                    Layout.fillWidth: true
                    implicitHeight: 44
                    Accessible.name: win.trText.design
                    model: [win.trText.auto, win.trText.light, win.trText.dark]
                    currentIndex: prefs.theme
                    onActivated: index => prefs.theme = index
                }
                Copy {
                    visible: prefs.theme === 0
                    color: win.sub
                    text: win.trText.palette + ": " + (win.livePalette ? win.trText.found : win.trText.missing)
                }
                Switch {
                    Layout.fillWidth: true
                    implicitHeight: Math.max(44, implicitContentHeight + 16)
                    text: win.trText.expert
                    checked: prefs.expert
                    onToggled: prefs.expert = checked
                }
            }
            Tile {
                visible: win.page.id !== "preferences"
                Copy { text: win.trText.planned; color: win.accent; font.weight: Font.DemiBold }
                Copy {
                    text: win.page.id === "system" ? win.trText.remainingSystem
                        : win.page.id === "sound" && win.hasAudio ? win.trText.audioFuture : win.page[win.lang][1]
                    font.pixelSize: 16
                }
                Copy { text: win.trText.notice; color: win.sub }
                Action {
                    visible: win.page.id !== "system"
                    text: win.trText.back
                    onClicked: win.choose("system")
                }
            }
        }
    }
}
