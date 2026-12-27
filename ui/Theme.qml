pragma Singleton
import QtQuick

QtObject {
    property bool dark: false

    readonly property color canvas: dark ? "#141714" : "#f5f3eb"
    readonly property color sidebar: dark ? "#101310" : "#e9ebde"
    readonly property color panel: dark ? "#1c211b" : "#fdfbf4"
    readonly property color raised: dark ? "#242a22" : "#eeefe3"
    readonly property color hover: dark ? "#2c3429" : "#e3e8d7"
    readonly property color border: dark ? "#3b4537" : "#c9d0bb"
    readonly property color text: dark ? "#f1f5ec" : "#27372b"
    readonly property color muted: dark ? "#b2beb0" : "#54624f"
    readonly property color accent: dark ? "#dbf68a" : "#496140"
    readonly property color accentHover: dark ? "#e7ffa6" : "#3d5734"
    readonly property color accentDown: dark ? "#acc55d" : "#32492a"
    readonly property color accentInk: dark ? "#18200e" : "#fbfaf0"
    readonly property color accentPanel: dark ? "#282f1f" : "#dee7ce"
    readonly property color focus: dark ? "#dbf68a" : "#3c704a"
    readonly property color danger: dark ? "#ffb2a7" : "#852f2b"
    readonly property color dangerBorder: dark ? "#87534b" : "#c78376"
    readonly property color deck: dark ? "#171d16" : "#dfe5d2"
    readonly property color deckEdge: dark ? "#121411" : "#bfc8ac"
    readonly property color keyFace: dark ? "#30382c" : "#fbf9ee"
    readonly property color keyEdge: dark ? "#151914" : "#aeb99c"
    readonly property color keyRim: dark ? "#586350" : "#c6ccb7"
    readonly property color keyHighlight: dark ? "#778d4f" : "#779462"
    readonly property color keyGloss: dark ? "#485342" : "#fffdf5"
    readonly property string family: Qt.application.font.family
    readonly property string mono: "monospace"
}
