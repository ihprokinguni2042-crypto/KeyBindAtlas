import QtQuick

Item {
    id: tile

    required property string legend
    property bool pressed: false
    property int pointSize: 12
    property int tileHeight: 29
    property int horizontalInset: 16

    implicitWidth: Math.max(tileHeight, mark.implicitWidth + horizontalInset)
    implicitHeight: tileHeight
    Accessible.ignored: true

    Rectangle {
        anchors.fill: parent
        radius: Math.max(3, tile.height * 0.21)
        color: tile.pressed ? Theme.keyHighlight : Theme.keyEdge
        border.color: tile.pressed ? Theme.focus : Theme.keyRim
    }

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 1
        anchors.rightMargin: 1
        anchors.topMargin: tile.pressed ? 2 : 1
        anchors.bottomMargin: tile.pressed ? 2 : Math.max(3, tile.height * 0.14)
        radius: Math.max(3, tile.height * 0.19)
        color: tile.pressed ? Theme.accentPanel : Theme.keyFace
        border.color: tile.pressed ? Theme.focus : Theme.keyGloss

        Text {
            id: mark
            anchors.verticalCenter: parent.verticalCenter
            anchors.horizontalCenter: parent.horizontalCenter
            width: Math.min(implicitWidth, Math.max(0, parent.width - 3))
            horizontalAlignment: Text.AlignHCenter
            text: tile.legend
            color: tile.pressed ? Theme.accent : Theme.text
            font.family: Theme.mono
            font.pixelSize: tile.pointSize
            font.weight: tile.pressed ? Font.DemiBold : Font.Normal
            elide: Text.ElideRight
        }
    }
}
