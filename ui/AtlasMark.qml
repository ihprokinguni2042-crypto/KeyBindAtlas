import QtQuick

Item {
    id: mark

    implicitWidth: 43
    implicitHeight: 33
    Accessible.ignored: true

    Rectangle {
        anchors.fill: parent
        radius: 7
        color: Theme.accent
    }

    Rectangle {
        anchors.fill: parent
        anchors.topMargin: 1
        anchors.bottomMargin: 4
        anchors.leftMargin: 1
        anchors.rightMargin: 1
        radius: 6
        color: Theme.accentPanel
        border.color: Theme.keyGloss
    }

    Repeater {
        model: 10

        Rectangle {
            required property int index
            width: 4.8
            height: 4.5
            radius: 1
            x: 6.3 + (index % 5) * 6.3
            y: 6.5 + Math.floor(index / 5) * 7
            color: index === 7 ? Theme.focus : Theme.accent
            opacity: index === 7 ? 1 : 0.76
        }
    }

    Rectangle {
        x: 12.7
        y: 21
        width: mark.width - 25.4
        height: 4.2
        radius: 1.2
        color: Theme.accent
    }
}
