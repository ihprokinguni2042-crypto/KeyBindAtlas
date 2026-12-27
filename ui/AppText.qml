import QtQuick
import QtQuick.Controls

Label {
    property bool secondary: false
    textFormat: Text.PlainText
    color: secondary ? Theme.muted : Theme.text
    font.family: Theme.family
    font.pixelSize: 14
}
