import QtQuick
import QtQuick.Layouts

RowLayout {
    id: caps

    property string sequence: ""
    property bool highlighted: false
    property bool large: false

    spacing: 4
    Accessible.role: Accessible.StaticText
    Accessible.name: sequence

    function tokens(sequence: string): list<string> {
        if (sequence.length === 0)
            return [];
        if (sequence.endsWith("++"))
            return sequence.slice(0, -2).split("+").concat(["+"]);
        return sequence.split("+");
    }

    Repeater {
        model: caps.tokens(caps.sequence)

        KeyTile {
            required property string modelData
            legend: modelData
            pressed: caps.highlighted
            tileHeight: caps.large ? 36 : 27
            pointSize: caps.large ? 14 : 12
            horizontalInset: caps.large ? 19 : 12
        }
    }
}
