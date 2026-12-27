import QtQuick
import QtQuick.Controls

Button {
    id: control

    property string variant: "secondary"
    readonly property bool accent: variant === "accent"
    readonly property bool plain: variant === "plain"
    readonly property bool destructive: variant === "danger"

    implicitWidth: Math.max(42, label.implicitWidth + leftPadding + rightPadding)
    implicitHeight: 38
    horizontalPadding: 13
    verticalPadding: 7
    hoverEnabled: true

    contentItem: Text {
        id: label
        text: control.text
        color: !control.enabled ? Theme.muted
             : control.accent ? Theme.accentInk
             : control.destructive ? Theme.danger : Theme.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        font.family: Theme.family
        font.pixelSize: 14
        font.weight: Font.DemiBold
    }

    background: Rectangle {
        radius: 7
        color: control.accent && control.enabled
            ? (control.down ? Theme.accentDown : control.hovered ? Theme.accentHover : Theme.accent)
            : control.down || control.hovered ? Theme.hover
            : control.plain ? "transparent" : Theme.raised
        border.color: control.visualFocus ? Theme.focus
                      : control.accent && control.enabled || control.plain ? "transparent"
                      : Theme.border
        border.width: control.visualFocus ? 2 : 1
        opacity: control.enabled ? 1 : 0.65
    }
}
