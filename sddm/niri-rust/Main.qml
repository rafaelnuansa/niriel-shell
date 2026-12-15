import QtQuick
import QtQuick.Controls

// Niri Rust login screen. Colours, wallpaper and corner radius come from theme.conf, written by Niri Rust > Lock & screensaver.
Rectangle {
    id: root
    width: 1920; height: 1080
    color: config.bg
    property color accent: config.accent
    property color fg: config.fg
    property int radius: parseInt(config.radius)

    Image {
        anchors.fill: parent
        source: config.background !== "" ? Qt.resolvedUrl(config.background) : ""
        fillMode: Image.PreserveAspectCrop
        visible: status === Image.Ready
    }
    Rectangle { anchors.fill: parent; color: config.bg; opacity: parseFloat(config.scrim) }

    Column {
        anchors.top: parent.top; anchors.topMargin: parent.height * 0.1
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 4
        Text { id: clock; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; font.pixelSize: 96; font.bold: true; text: Qt.formatTime(new Date(), "hh:mm") }
        Text { id: date; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; opacity: 0.8; font.pixelSize: 22; text: Qt.formatDate(new Date(), "dddd, d MMMM yyyy") }
        Timer { interval: 1000; running: true; repeat: true; onTriggered: { clock.text = Qt.formatTime(new Date(), "hh:mm"); date.text = Qt.formatDate(new Date(), "dddd, d MMMM yyyy") } }
    }

    Rectangle {
        id: card
        anchors.centerIn: parent; anchors.verticalCenterOffset: parent.height * 0.12
        width: 380; height: col.implicitHeight + 48
        radius: root.radius + 6
        color: Qt.rgba(Qt.color(config.bg).r, Qt.color(config.bg).g, Qt.color(config.bg).b, parseFloat(config.cardAlpha))
        border.width: 1; border.color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.12)

        Column {
            id: col
            anchors.centerIn: parent; width: parent.width - 48; spacing: 14
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter; width: 72; height: 72; radius: 36; color: root.accent
                Text { anchors.centerIn: parent; text: (userBox.currentText || "?").charAt(0).toUpperCase(); color: "#ffffff"; font.pixelSize: 34; font.bold: true }
            }
            ComboBox {
                id: userBox
                width: parent.width; model: userModel; textRole: "name"; currentIndex: userModel.lastIndex
                font.pixelSize: 16
                background: Rectangle { radius: root.radius; color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.08) }
                contentItem: Text { leftPadding: 12; text: parent.displayText; color: root.fg; font: parent.font; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
                indicator: Item {}
            }
            TextField {
                id: pass
                width: parent.width; height: 44; echoMode: TextInput.Password; placeholderText: "Password"; font.pixelSize: 16; focus: true
                color: root.fg; placeholderTextColor: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.55)
                background: Rectangle { radius: root.radius; color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.08); border.width: pass.activeFocus ? 2 : 0; border.color: root.accent }
                onAccepted: sddm.login(userBox.currentText, pass.text, sessionBox.currentIndex)
                rightPadding: 64
                Text {
                    anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter
                    text: pass.echoMode === TextInput.Password ? "Show" : "Hide"; color: root.accent; font.pixelSize: 13; font.bold: true
                    MouseArea { anchors.fill: parent; anchors.margins: -8; cursorShape: Qt.PointingHandCursor; onClicked: pass.echoMode = pass.echoMode === TextInput.Password ? TextInput.Normal : TextInput.Password }
                }
            }
            Text { id: msg; width: parent.width; horizontalAlignment: Text.AlignHCenter; color: "#f2b8b5"; font.pixelSize: 13; text: ""; visible: text !== "" }
            Button {
                width: parent.width; height: 44; text: "Log in"
                contentItem: Text { text: parent.text; color: "#ffffff"; font.pixelSize: 16; font.bold: true; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                background: Rectangle { radius: root.radius; color: root.accent; opacity: parent.down ? 0.8 : 1 }
                onClicked: sddm.login(userBox.currentText, pass.text, sessionBox.currentIndex)
            }
            ComboBox {
                id: sessionBox; width: parent.width; model: sessionModel; textRole: "name"; currentIndex: sessionModel.lastIndex; font.pixelSize: 13
                background: Rectangle { radius: root.radius; color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.08) }
                contentItem: Text { leftPadding: 12; text: parent.displayText; color: root.fg; font: parent.font; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
                indicator: Item {}
            }
        }
    }

    Row {
        anchors.bottom: parent.bottom; anchors.right: parent.right; anchors.margins: 28; spacing: 12
        Repeater {
            model: [ { t: "Suspend", a: 0 }, { t: "Restart", a: 1 }, { t: "Shut down", a: 2 } ]
            Button {
                text: modelData.t; font.pixelSize: 13
                visible: modelData.a === 0 ? sddm.canSuspend : modelData.a === 1 ? sddm.canReboot : sddm.canPowerOff
                contentItem: Text { text: parent.text; color: root.fg; font: parent.font; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter }
                background: Rectangle { radius: root.radius; color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, parent.hovered ? 0.18 : 0.10) }
                onClicked: modelData.a === 0 ? sddm.suspend() : modelData.a === 1 ? sddm.reboot() : sddm.powerOff()
            }
        }
    }

    Connections {
        target: sddm
        function onLoginFailed() { msg.text = "Wrong password, try again"; pass.text = ""; pass.forceActiveFocus() }
        function onLoginSucceeded() { msg.text = "" }
    }
    Component.onCompleted: pass.forceActiveFocus()
}
