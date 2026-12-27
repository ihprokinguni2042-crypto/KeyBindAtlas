import QtQuick
import QtQuick.Controls

Dialog {
    id: sheet

    modal: true
    focus: true
    padding: 20
    closePolicy: Popup.CloseOnEscape

    Overlay.modal: Rectangle { color: "#96101210" }

    background: Rectangle {
        color: Theme.panel
        border.color: Theme.border
        radius: 13
    }

    header: Label {
        text: sheet.title
        visible: text.length > 0
        topPadding: 18
        bottomPadding: 3
        leftPadding: 20
        rightPadding: 20
        color: Theme.text
        font.family: Theme.family
        font.pixelSize: 22
        font.weight: Font.DemiBold
        wrapMode: Text.Wrap
    }
}
