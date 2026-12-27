import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: heading

    required property string title
    property string description: ""
    spacing: 5

    AppText {
        text: heading.title
        font.pixelSize: 32
        font.weight: Font.DemiBold
        Layout.fillWidth: true
        elide: Text.ElideRight
        Accessible.role: Accessible.Heading
    }

    AppText {
        visible: text.length > 0
        text: heading.description
        secondary: true
        Layout.fillWidth: true
        wrapMode: Text.Wrap
    }
}
