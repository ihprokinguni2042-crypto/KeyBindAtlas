import QtQuick
import QtQuick.Controls

ComboBox {
    id: control

    implicitHeight: 39
    leftPadding: 12
    rightPadding: 28
    hoverEnabled: true

    indicator: Text {
        x: control.width - 18
        y: Math.floor((control.height - height) / 2)
        text: "▾"
        color: Theme.accent
        font.pixelSize: 15
        Accessible.ignored: true
    }

    contentItem: Text {
        text: control.displayText
        textFormat: Text.PlainText
        color: control.enabled ? Theme.text : Theme.muted
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        font.family: Theme.family
        font.pixelSize: 14
    }

    background: Rectangle {
        radius: 7
        color: control.hovered || control.down ? Theme.hover : Theme.raised
        border.color: control.visualFocus ? Theme.focus : Theme.border
        border.width: control.visualFocus ? 2 : 1
    }
}
