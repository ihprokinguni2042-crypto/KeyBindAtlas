import QtQuick
import QtQuick.Controls

TextField {
    id: control

    implicitHeight: 40
    leftPadding: 12
    rightPadding: 12
    selectByMouse: true
    color: Theme.text
    placeholderTextColor: Theme.muted
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentInk
    font.family: Theme.family
    font.pixelSize: 14
    background: Rectangle {
        color: Theme.canvas
        border.color: control.activeFocus ? Theme.focus : Theme.border
        border.width: control.activeFocus ? 2 : 1
        radius: 7
    }
}
