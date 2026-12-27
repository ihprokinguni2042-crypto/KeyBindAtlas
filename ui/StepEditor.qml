import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: step

    required property var value
    property int position: -1
    property bool removable: false

    signal changed(var value)
    signal removeRequested()
    signal moveRequested(int displacement)

    property bool canMoveUp: false
    property bool canMoveDown: false

    spacing: 8

    RowLayout {
        Layout.fillWidth: true
        visible: step.position >= 0
        spacing: 8

        AppText {
            Layout.fillWidth: true
            text: "Step " + (step.position + 1)
            font.weight: Font.DemiBold
        }

        PickList {
            id: kind
            Accessible.name: "Step action"
            textRole: "label"
            valueRole: "type"
            model: [
                { label: "Launch application", type: "launch" },
                { label: "Run command", type: "command" },
                { label: "Send notification", type: "event" }
            ]
            currentIndex: indexOfValue(step.value.type)
            onActivated: step.changeKind(currentValue)
        }

        ActionButton {
            text: "↑"
            variant: "plain"
            Accessible.name: "Move step earlier"
            enabled: step.canMoveUp
            onClicked: step.moveRequested(-1)
        }
        ActionButton {
            text: "↓"
            variant: "plain"
            Accessible.name: "Move step later"
            enabled: step.canMoveDown
            onClicked: step.moveRequested(1)
        }
        ActionButton {
            text: "×"
            variant: "plain"
            Accessible.name: "Remove step"
            enabled: step.removable
            onClicked: step.removeRequested()
        }
    }

    AppText {
        text: step.value.type === "event" ? "Notification text" : "Executable"
        secondary: true
    }
    SheetField {
        id: actionValue
        objectName: step.value.type === "event" ? "eventTitleField" : "executableField"
        Layout.fillWidth: true
        text: step.value.type === "event" ? step.value.name : (step.value.argv[0] || "")
        placeholderText: step.value.type === "event" ? "Notification text" : "/absolute/path/to/program"
        Accessible.name: step.value.type === "event" ? "Notification text" : "Absolute path to executable"
        onTextEdited: {
            if (step.value.type === "event") {
                step.changed({ type: "event", name: text });
            } else {
                step.updateArgument(0, text);
            }
        }
    }

    Repeater {
        model: step.value.type === "event" ? 0 : Math.max(0, step.value.argv.length - 1)

        RowLayout {
            id: argument
            required property int index
            Layout.fillWidth: true

            SheetField {
                Layout.fillWidth: true
                text: step.value.argv[argument.index + 1]
                placeholderText: "Argument " + (argument.index + 1)
                Accessible.name: placeholderText
                onTextEdited: step.updateArgument(argument.index + 1, text)
            }
            ActionButton {
                text: "×"
                variant: "plain"
                Accessible.name: "Remove argument " + (argument.index + 1)
                onClicked: {
                    const argv = step.value.argv.slice();
                    argv.splice(argument.index + 1, 1);
                    step.changed({ type: step.value.type, argv: argv });
                }
            }
        }
    }

    ActionButton {
        text: "＋  Add argument"
        variant: "plain"
        visible: step.value.type !== "event"
        enabled: visible && step.value.argv.length < 64
        onClicked: step.changed({ type: step.value.type, argv: step.value.argv.concat([""]) })
    }

    function changeKind(type: string): void {
        if (type === "event") {
            step.changed({ type: "event", name: "" });
        } else {
            step.changed({ type: type, argv: step.value.argv || [""] });
        }
    }

    function updateArgument(index: int, value: string): void {
        const argv = step.value.argv.slice();
        argv[index] = value;
        step.changed({ type: step.value.type, argv: argv });
    }
}
