import QtQuick
import QtQuick.Controls
import QtQuick.Effects

// Niriel login screen. Everything (colours, wallpaper, layout style, clock and date format, avatar and field shape)
// comes from theme.conf, written by Niriel > Lock & screensaver, so the lock screen and this one match.
Rectangle {
    id: root
    width: 1920; height: 1080
    color: config.bg
    property color accent: config.accent
    property color fg: config.fg
    property int radius: parseInt(config.radius)
    property int user: userModel.lastIndex
    property int session: sessionModel.lastIndex
    readonly property string style: config.style !== "" ? config.style : "centered"   // centered | left | card | minimal
    readonly property bool leftAl: style === "left"
    readonly property bool card: style === "card"
    readonly property bool minimal: style === "minimal"
    readonly property string font_: config.font !== "" ? config.font : "SF Pro Display"
    readonly property string icons: "Material Symbols Outlined"
    readonly property int clockSize: parseInt(config.clockSize) > 0 ? parseInt(config.clockSize) : 120
    readonly property string avatarShape: config.avatar !== "" ? config.avatar : "circle"  // circle | rounded | none
    readonly property string fieldShape: config.field !== "" ? config.field : "pill"       // pill | rounded | square
    function a(c, o) { return Qt.rgba(c.r, c.g, c.b, o) }
    function userName() { return userModel.data(userModel.index(user, 0), Qt.UserRole + 1) }
    function sessionName() { return sessionModel.data(sessionModel.index(session, 0), Qt.UserRole + 4) }
    function login() { if (pass.text !== "") sddm.login(userName(), pass.text, session) }
    function fmtTime() { return Qt.formatTime(new Date(), config.timeFmt) }
    function fmtDate() { return config.dateFmt === "" ? "" : Qt.formatDate(new Date(), config.dateFmt) }

    Image {
        id: bg
        anchors.fill: parent
        source: config.background !== "" ? Qt.resolvedUrl(config.background) : ""
        fillMode: Image.PreserveAspectCrop
        visible: false
    }
    MultiEffect { anchors.fill: parent; source: bg; blurEnabled: parseFloat(config.blur) > 0; blur: parseFloat(config.blur); blurMax: 48; visible: bg.status === Image.Ready }
    Rectangle { anchors.fill: parent; color: config.bg; opacity: parseFloat(config.scrim) }

    Rectangle {  // the card behind the login in the "card" style
        visible: root.card
        width: 380; height: 330; radius: root.radius + 8
        anchors.horizontalCenter: parent.horizontalCenter; y: loginCol.y - 36
        color: root.a(config.bg, parseFloat(config.cardAlpha)); border.width: 1; border.color: root.a(root.fg, 0.14)
    }

    Column {
        id: clockCol
        spacing: 2
        x: root.leftAl ? root.width * 0.06 : (root.width - width) / 2
        y: root.minimal ? root.height * 0.30 : root.height * (root.card ? 0.07 : 0.09)
        Text { id: date; x: root.leftAl ? 0 : (parent.width - width) / 2; color: root.fg; opacity: 0.85; font.family: root.font_; font.pixelSize: 24; font.weight: Font.Medium; text: root.fmtDate(); visible: text !== "" }
        Text { id: clock; x: root.leftAl ? 0 : (parent.width - width) / 2; color: root.fg; font.family: root.font_; font.pixelSize: root.clockSize; font.weight: Font.DemiBold; text: root.fmtTime() }
        Timer { interval: 1000; running: true; repeat: true; onTriggered: { clock.text = root.fmtTime(); date.text = root.fmtDate() } }
    }

    Column {
        id: loginCol
        width: 240
        spacing: 14
        x: root.leftAl ? root.width * 0.06 : (root.width - width) / 2
        y: root.leftAl ? root.height - height - root.height * 0.12
         : root.minimal ? clockCol.y + clockCol.height + 48
         : root.card ? root.height * 0.5 - height / 2 + 24
         : root.height * 0.64 - height / 2
        Rectangle {
            visible: root.avatarShape !== "none" && !root.minimal
            x: root.leftAl ? 0 : (parent.width - width) / 2; width: 88; height: 88; radius: root.avatarShape === "rounded" ? 22 : 44; color: root.a(root.fg, 0.16)
            Text { anchors.centerIn: parent; text: "person"; color: root.fg; font.family: root.icons; font.pixelSize: 52; opacity: 0.9 }
            MouseArea { anchors.fill: parent; enabled: userModel.count > 1; onClicked: root.user = (root.user + 1) % userModel.count }
        }
        Text { visible: !root.minimal; x: root.leftAl ? 0 : (parent.width - width) / 2; text: root.userName() || ""; color: root.fg; font.family: root.font_; font.pixelSize: 20; font.weight: Font.DemiBold }

        TextField {
            id: pass
            x: root.leftAl ? 0 : (parent.width - width) / 2
            width: 240; height: 36; echoMode: TextInput.Password; placeholderText: "Enter Password"; focus: true
            font.family: root.font_; font.pixelSize: 14; color: root.fg; placeholderTextColor: root.a(root.fg, 0.6)
            leftPadding: 16; rightPadding: 40; verticalAlignment: TextInput.AlignVCenter
            background: Rectangle { radius: root.fieldShape === "pill" ? height / 2 : root.fieldShape === "rounded" ? 10 : 2; color: root.a(root.fg, 0.16); border.width: 1; border.color: root.a(root.fg, pass.activeFocus ? 0.35 : 0.14) }
            onAccepted: root.login()
            Rectangle {
                anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter
                width: 24; height: 24; radius: root.fieldShape === "square" ? 2 : 12; color: root.a(root.fg, 0.3); visible: pass.text !== ""
                Text { anchors.centerIn: parent; text: "arrow_forward"; color: root.fg; font.family: root.icons; font.pixelSize: 16 }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.login() }
            }
        }
        Text { id: msg; x: root.leftAl ? 0 : (parent.width - width) / 2; color: "#ff8a80"; font.family: root.font_; font.pixelSize: 13; text: ""; opacity: text !== "" ? 1 : 0 }
    }

    // Session picker: click to cycle.
    Row {
        anchors.bottom: parent.bottom; anchors.left: parent.left; anchors.margins: 32; spacing: 6; visible: sessionModel.count > 1
        Text { text: "desktop_windows"; color: root.fg; opacity: 0.8; font.family: root.icons; font.pixelSize: 18; anchors.verticalCenter: parent.verticalCenter }
        Text { text: root.sessionName() || ""; color: root.fg; opacity: 0.8; font.family: root.font_; font.pixelSize: 13; anchors.verticalCenter: parent.verticalCenter }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: root.session = (root.session + 1) % sessionModel.count }
    }

    Row {
        anchors.bottom: parent.bottom; anchors.right: root.leftAl ? parent.right : undefined; anchors.horizontalCenter: root.leftAl ? undefined : parent.horizontalCenter
        anchors.bottomMargin: 32; anchors.rightMargin: 32; spacing: 28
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
