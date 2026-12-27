import QtQuick
import QtQuick.Controls
import QtQuick.Window

ActionButton {
    id: control

    required property var keyFormatter
    property string sequence: ""
    property bool recording: false
    property string hint: ""
    readonly property bool windowActive: Window.window?.active || false
    signal captured(string sequence)

    text: recording ? "Press a combination\u2026" : "Record shortcut"
    variant: recording ? "accent" : "secondary"
    Accessible.description: recording ? "Press Escape to cancel recording." : "Capture one shortcut in this window."

    function stop(): void {
        recording = false;
        hint = "";
    }

    onClicked: {
        if (recording) {
            stop();
        } else {
            forceActiveFocus(Qt.OtherFocusReason);
            recording = true;
        }
    }
    onActiveFocusChanged: {
        if (!activeFocus)
            stop();
    }
    onEnabledChanged: {
        if (!enabled)
            stop();
    }

    onWindowActiveChanged: {
        if (!windowActive)
            stop();
    }

    Keys.priority: Keys.BeforeItem
    Keys.onPressed: event => {
        if (!control.recording || !control.activeFocus || !control.windowActive)
            return;

        event.accepted = true;
        if (event.isAutoRepeat)
            return;
        if (event.key === Qt.Key_Escape) {
            control.stop();
            return;
        }
        if (control.keyFormatter.isModifier(event.key))
            return;

        const value = control.keyFormatter.format(event.key, event.modifiers);
        if (value.length === 0) {
            control.hint = "Use a modifier and a key, or press a function key.";
            return;
        }

        control.stop();
        control.captured(value);
    }
}
