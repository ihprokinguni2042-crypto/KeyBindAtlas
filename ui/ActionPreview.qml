import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: preview

    required property var action
    spacing: 9

    function typeLabel(type: string): string {
        switch (type) {
        case "launch": return "Launch application";
        case "command": return "Run command";
        case "event": return "Send notification";
        case "sequence": return "Run sequence";
        default: return "Unknown action";
        }
    }

    function detail(action): string {
        const value = action.type === "event" ? action.name : action.argv;
        return (JSON.stringify(value) || "")
            .replace(/[\u007f-\u009f\u061c\u200e\u200f\u2028-\u202e\u2066-\u2069]/g,
                     character => "\\u" + character.charCodeAt(0).toString(16).padStart(4, "0"));
    }

    Repeater {
        model: preview.action ? (preview.action.type === "sequence" ? preview.action.steps || [] : [preview.action]) : []

        ColumnLayout {
            id: step

            required property var modelData
            required property int index
            Layout.fillWidth: true
            spacing: 4

            AppText {
                Layout.fillWidth: true
                text: (preview.action.type === "sequence" ? (step.index + 1) + ". " : "")
                      + preview.typeLabel(step.modelData.type || "")
                font.weight: Font.DemiBold
                wrapMode: Text.Wrap
            }

            TextArea {
                Layout.fillWidth: true
                text: preview.detail(step.modelData)
                textFormat: TextEdit.PlainText
                readOnly: true
                selectByMouse: true
                wrapMode: TextEdit.WrapAnywhere
                color: Theme.muted
                font.family: Theme.mono
                font.pixelSize: 13
                padding: 9
                Accessible.name: "Action details"
                background: Rectangle {
                    radius: 5
                    color: Theme.canvas
                    border.color: Theme.border
                }
            }
        }
    }
}
