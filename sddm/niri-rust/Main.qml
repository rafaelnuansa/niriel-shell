import QtQuick
import QtQuick.Controls
import QtQuick.Effects

// Niri Rust login screen, macOS-style. Colours, wallpaper and radius come from theme.conf, written by Niri Rust > Lock & screensaver.
Rectangle {
    id: root
    width: 1920; height: 1080
    color: config.bg
    property color accent: config.accent
    property color fg: config.fg
    property int radius: parseInt(config.radius)
    property int user: userModel.lastIndex
    property int session: sessionModel.lastIndex
    readonly property string font_: "SF Pro Display"
    readonly property string icons: "Material Symbols Outlined"
    function a(c, o) { return Qt.rgba(c.r, c.g, c.b, o) }
    function userName() { return userModel.data(userModel.index(user, 0), Qt.UserRole + 1) }
    function sessionName() { return sessionModel.data(sessionModel.index(session, 0), Qt.UserRole + 4) }
    function login() { if (pass.text !== "") sddm.login(userName(), pass.text, session) }

    Image {
        id: bg
        anchors.fill: parent
        source: config.background !== "" ? Qt.resolvedUrl(config.background) : ""
        fillMode: Image.PreserveAspectCrop
        visible: false
    }
    MultiEffect { anchors.fill: parent; source: bg; blurEnabled: true; blur: 1.0; blurMax: 48; visible: bg.status === Image.Ready }
    Rectangle { anchors.fill: parent; color: config.bg; opacity: parseFloat(config.scrim) }

    Column {
        anchors.top: parent.top; anchors.topMargin: parent.height * 0.09
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 2
        Text { id: date; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; opacity: 0.85; font.family: root.font_; font.pixelSize: 24; font.weight: Font.Medium; text: Qt.formatDate(new Date(), "dddd, d MMMM") }
        Text { id: clock; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; font.family: root.font_; font.pixelSize: 120; font.weight: Font.DemiBold; text: Qt.formatTime(new Date(), "hh:mm") }
        Timer { interval: 1000; running: true; repeat: true; onTriggered: { clock.text = Qt.formatTime(new Date(), "hh:mm"); date.text = Qt.formatDate(new Date(), "dddd, d MMMM") } }
    }

    Column {
        anchors.centerIn: parent; anchors.verticalCenterOffset: parent.height * 0.14
        spacing: 14
        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter; width: 88; height: 88; radius: 44; color: root.a(root.fg, 0.16)
            Text { anchors.centerIn: parent; text: "person"; color: root.fg; font.family: root.icons; font.pixelSize: 52; opacity: 0.9 }
            MouseArea { anchors.fill: parent; enabled: userModel.count > 1; onClicked: root.user = (root.user + 1) % userModel.count }
        }
        Text { anchors.horizontalCenter: parent.horizontalCenter; text: root.userName() || ""; color: root.fg; font.family: root.font_; font.pixelSize: 20; font.weight: Font.DemiBold }

        TextField {
            id: pass
            anchors.horizontalCenter: parent.horizontalCenter
            width: 240; height: 36; echoMode: TextInput.Password; placeholderText: "Enter Password"; focus: true
            font.family: root.font_; font.pixelSize: 14; color: root.fg; placeholderTextColor: root.a(root.fg, 0.6)
            leftPadding: 16; rightPadding: 40; verticalAlignment: TextInput.AlignVCenter
            background: Rectangle { radius: height / 2; color: root.a(root.fg, 0.16); border.width: 1; border.color: root.a(root.fg, pass.activeFocus ? 0.35 : 0.14) }
            onAccepted: root.login()
            Rectangle {
                anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter
                width: 24; height: 24; radius: 12; color: root.a(root.fg, 0.3); visible: pass.text !== ""
                Text { anchors.centerIn: parent; text: "arrow_forward"; color: root.fg; font.family: root.icons; font.pixelSize: 16 }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.login() }
            }
        }
        Text { id: msg; anchors.horizontalCenter: parent.horizontalCenter; color: "#ff8a80"; font.family: root.font_; font.pixelSize: 13; text: ""; opacity: text !== "" ? 1 : 0 }
    }

    // Session picker: click to cycle.
    Row {
        anchors.bottom: parent.bottom; anchors.left: parent.left; anchors.margins: 32; spacing: 6; visible: sessionModel.count > 1
        Text { text: "desktop_windows"; color: root.fg; opacity: 0.8; font.family: root.icons; font.pixelSize: 18; anchors.verticalCenter: parent.verticalCenter }
        Text { text: root.sessionName() || ""; color: root.fg; opacity: 0.8; font.family: root.font_; font.pixelSize: 13; anchors.verticalCenter: parent.verticalCenter }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.session = (root.session + 1) % sessionModel.count }
    }

    Row {
        anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottomMargin: 32; spacing: 28
        Repeater {
            model: [ { i: "bedtime", t: "Sleep", a: 0 }, { i: "restart_alt", t: "Restart", a: 1 }, { i: "power_settings_new", t: "Shut Down", a: 2 } ]
            Column {
                spacing: 6
                visible: modelData.a === 0 ? sddm.canSuspend : modelData.a === 1 ? sddm.canReboot : sddm.canPowerOff
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter; width: 44; height: 44; radius: 22
                    color: root.a(root.fg, ma.containsMouse ? 0.26 : 0.14)
                    Text { anchors.centerIn: parent; text: modelData.i; color: root.fg; font.family: root.icons; font.pixelSize: 24 }
                    MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                        onClicked: modelData.a === 0 ? sddm.suspend() : modelData.a === 1 ? sddm.reboot() : sddm.powerOff() }
                }
                Text { anchors.horizontalCenter: parent.horizontalCenter; text: modelData.t; color: root.fg; opacity: 0.8; font.family: root.font_; font.pixelSize: 12 }
            }
        }
    }

    Connections {
        target: sddm
        function onLoginFailed() { msg.text = "Incorrect password"; pass.text = ""; pass.forceActiveFocus() }
        function onLoginSucceeded() { msg.text = "" }
    }
    Component.onCompleted: pass.forceActiveFocus()
}
