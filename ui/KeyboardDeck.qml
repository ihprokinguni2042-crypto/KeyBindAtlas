import QtQuick
import QtQuick.Layouts

Item {
    id: deck

    property string sequence: ""
    property bool recording: false
    readonly property var activeKeys: sequence.endsWith("++")
        ? sequence.slice(0, -2).split("+").concat(["+"]) : sequence.split("+")
    readonly property var rows: [
        ["Esc", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12"],
        ["`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "=", ["Backspace", "Back", 1.7]],
        [["Tab", "Tab", 1.45], "Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P", "[", "]", ["\\", "\\", 1.3]],
        [["CapsLock", "Caps", 1.7], "A", "S", "D", "F", "G", "H", "J", "K", "L", ";", "'", ["Return", "Enter", 2.05]],
        [["Shift", "Shift", 2.1], "Z", "X", "C", "V", "B", "N", "M", ",", ".", "/", ["Shift", "Shift", 2.2]],
        [["Ctrl", "Ctrl", 1.4], ["Meta", "Meta", 1.3], ["Alt", "Alt", 1.3], ["Space", "", 5.5],
         ["Alt", "Alt", 1.2], ["Ctrl", "Ctrl", 1.2], ["Left", "←", 1], ["Up", "↑", 1], ["Down", "↓", 1], ["Right", "→", 1]]
    ]

    implicitWidth: 430
    implicitHeight: 155
    Accessible.ignored: true

    function keyWeight(key): real {
        return typeof key === "string" ? 1 : key[2];
    }

    function highlighted(key: string): bool {
        if (key === "Return")
            return activeKeys.includes("Return") || activeKeys.includes("Enter");
        if (key === "=" && activeKeys.includes("+"))
            return true;
        return activeKeys.includes(key);
    }

    Rectangle {
        anchors.fill: parent
        color: Theme.deckEdge
        radius: 14
        border.color: deck.recording ? Theme.focus : Theme.keyRim
        border.width: deck.recording ? 2 : 1
    }

    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 2
        anchors.rightMargin: 2
        anchors.topMargin: 2
        anchors.bottomMargin: 5
        radius: 12
        color: Theme.deck
        border.color: Theme.keyGloss
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.topMargin: 8
        anchors.bottomMargin: 10
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        spacing: 2

        Repeater {
            model: deck.rows

            Row {
                id: keyRow

                required property var modelData
                required property int index
                readonly property real units: modelData.reduce((total, key) => total + deck.keyWeight(key), 0)
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.preferredHeight: index === 0 ? 17 : 22
                spacing: 3

                Repeater {
                    model: keyRow.modelData

                    KeyTile {
                        id: tile

                        required property var modelData
                        readonly property string key: typeof modelData === "string" ? modelData : modelData[0]
                        legend: typeof modelData === "string" ? modelData : modelData[1]
                        pressed: deck.highlighted(key)
                        pointSize: deck.width < 360 ? 8 : 10
                        width: Math.max(0, (keyRow.width - (keyRow.modelData.length - 1) * keyRow.spacing)
                                        * deck.keyWeight(modelData) / keyRow.units)
                        height: keyRow.height
                    }
                }
            }
        }
    }
}
