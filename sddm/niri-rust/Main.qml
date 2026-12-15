import QtQuick
import QtQuick.Controls

// Niri Rust login screen, macOS style: no card, big clock, round avatar, pill password field.
// Colours, wallpaper and corner radius come from theme.conf, written by Niri Rust > Lock & screensaver.
Rectangle {
    id: root
    width: 1920; height: 1080
    color: config.bg
    property color accent: config.accent
    property color fg: config.fg
    property string face: "SF Pro"
    function tint(a) { return Qt.rgba(fg.r, fg.g, fg.b, a) }

    Image {
        anchors.fill: parent
        source: config.background !== "" ? Qt.resolvedUrl(config.background) : ""
        fillMode: Image.PreserveAspectCrop
        visible: status === Image.Ready
    }
    Rectangle { anchors.fill: parent; color: config.bg; opacity: parseFloat(config.scrim) }

    // date and time
    Column {
        anchors.top: parent.top; anchors.topMargin: parent.height * 0.09
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 2
        Text { font.family: root.face; id: date; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; opacity: 0.85; font.pixelSize: 24; font.weight: Font.Medium; text: Qt.formatDate(new Date(), "dddd, d MMMM") }
        Text { font.family: root.face; id: clock; anchors.horizontalCenter: parent.horizontalCenter; color: root.fg; font.pixelSize: 128; font.weight: Font.DemiBold; text: Qt.formatTime(new Date(), "hh:mm") }
        Timer { interval: 1000; running: true; repeat: true; onTriggered: { clock.text = Qt.formatTime(new Date(), "hh:mm"); date.text = Qt.formatDate(new Date(), "dddd, d MMMM") } }
    }

    // user, password
    Column {
        id: col
        anchors.centerIn: parent; anchors.verticalCenterOffset: parent.height * 0.17
        spacing: 14; width: 280

        Rectangle {
            anchors.horizontalCenter: parent.horizontalCenter; width: 96; height: 96; radius: 48
            color: Qt.rgba(root.fg.r, root.fg.g, root.fg.b, 0.18); border.width: 1; border.color: root.tint(0.25)
            Text { font.family: root.face; anchors.centerIn: parent; text: (userBox.currentText || "?").charAt(0).toUpperCase(); color: root.fg; font.pixelSize: 44; font.weight: Font.Medium }
        }
        // a single user shows as plain text; several turn it into a picker
        ComboBox {
            id: userBox
            font.family: root.face
            anchors.horizontalCenter: parent.horizontalCenter; width: parent.width
            model: userModel; textRole: "name"; currentIndex: userModel.lastIndex
            font.pixelSize: 20; font.weight: Font.Medium
            background: Item {}
            contentItem: Text { text: userBox.displayText; color: root.fg; font: userBox.font; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
            indicator: Item {}
        }
        TextField {
            id: pass
            font.family: root.face
            width: parent.width; height: 40; echoMode: TextInput.Password; placeholderText: "Enter Password"; font.pixelSize: 15; focus: true
            horizontalAlignment: TextInput.AlignHCenter; leftPadding: 44; rightPadding: 44
            color: root.fg; placeholderTextColor: root.tint(0.6); selectByMouse: true
            background: Rectangle { radius: height / 2; color: root.tint(0.16); border.width: pass.activeFocus ? 1.5 : 1; border.color: pass.activeFocus ? root.tint(0.55) : root.tint(0.22) }
            onAccepted: sddm.login(userBox.currentText, pass.text, sessionBox.currentIndex)
            // show / hide on the left, the go arrow on the right
            Text {
                font.family: root.face
                anchors.left: parent.left; anchors.leftMargin: 14; anchors.verticalCenter: parent.verticalCenter
                text: pass.echoMode === TextInput.Password ? "◉" : "◎"; color: root.tint(0.7); font.pixelSize: 16
                MouseArea { anchors.fill: parent; anchors.margins: -8; cursorShape: Qt.PointingHandCursor; onClicked: pass.echoMode = pass.echoMode === TextInput.Password ? TextInput.Normal : TextInput.Password }
            }
            Rectangle {
                anchors.right: parent.right; anchors.rightMargin: 5; anchors.verticalCenter: parent.verticalCenter
                width: 30; height: 30; radius: 15; color: pass.text.length > 0 ? root.accent : root.tint(0.18)
                Text { font.family: root.face; anchors.centerIn: parent; text: "→"; color: "#ffffff"; font.pixelSize: 16; font.weight: Font.DemiBold }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: sddm.login(userBox.currentText, pass.text, sessionBox.currentIndex) }
            }
        }
        Text { font.family: root.face; id: msg; width: parent.width; horizontalAlignment: Text.AlignHCenter; color: "#ffb4ab"; font.pixelSize: 13; text: ""; opacity: text !== "" ? 1 : 0; height: 16 }
    }

    // session picker, bottom left
    ComboBox {
        id: sessionBox
        font.family: root.face
        anchors.left: parent.left; anchors.bottom: parent.bottom; anchors.margins: 32
        width: 180; model: sessionModel; textRole: "name"; currentIndex: sessionModel.lastIndex; font.pixelSize: 13
        background: Item {}
        contentItem: Text { text: sessionBox.displayText; color: root.tint(0.8); font: sessionBox.font; verticalAlignment: Text.AlignVCenter; elide: Text.ElideRight }
        indicator: Item {}
    }

    // power, bottom centre: round buttons with a caption underneath
    Row {
        anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; anchors.bottomMargin: 36; spacing: 36
        Repeater {
            model: [ { t: "Sleep", g: "☾", a: 0 }, { t: "Restart", g: "↻", a: 1 }, { t: "Shut Down", g: "⏻", a: 2 } ]
            Column {
                spacing: 6
                visible: modelData.a === 0 ? sddm.canSuspend : modelData.a === 1 ? sddm.canReboot : sddm.canPowerOff
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter; width: 44; height: 44; radius: 22; color: root.tint(ma.containsMouse ? 0.30 : 0.16)
                    Text { font.family: root.face; anchors.centerIn: parent; text: modelData.g; color: root.fg; font.pixelSize: 20 }
                    MouseArea { id: ma; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: modelData.a === 0 ? sddm.suspend() : modelData.a === 1 ? sddm.reboot() : sddm.powerOff() }
                }
                Text { font.family: root.face; anchors.horizontalCenter: parent.horizontalCenter; text: modelData.t; color: root.tint(0.8); font.pixelSize: 12 }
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
