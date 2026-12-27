import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

SheetDialog {
    id: editor

    required property var atlas
    required property var keyFormatter
    property string targetProfile: ""
    property string bindingId: ""
    property string shortcut: ""
    property bool savingAttempted: false
    property string kind: "launch"
    property var steps: [{ type: "launch", argv: [""] }]

    title: bindingId ? "Edit binding" : "New binding"

    function edit(profile: string, binding): void {
        const action = binding ? atlas.actionFor(binding) : {};
        targetProfile = profile;
        bindingId = binding?.id || "";
        shortcut = binding?.shortcut || "";
        description.text = binding?.description || "";
        application.text = binding?.app || "";
        savingAttempted = false;
        kind = action.type || "launch";
        steps = kind === "sequence" ? action.steps.slice()
              : action.type ? [action] : [newStep(kind)];
        scroll.contentItem.contentY = 0;
        capture.stop();
        open();
    }

    function newStep(type: string): var {
        return type === "event" ? { type: "event", name: "" } : { type: type, argv: [""] };
    }

    function changeKind(type: string): void {
        const first = steps[0];
        kind = type;
        if (type === "sequence") {
            steps = [first, newStep("event")];
        } else if (type === first.type) {
            steps = [first];
        } else if (type !== "event" && first.argv) {
            steps = [{ type: type, argv: first.argv }];
        } else {
            steps = [newStep(type)];
        }
    }

    function updateStep(index: int, value): void {
        const updated = steps.slice();
        updated[index] = value;
        steps = updated;
    }

    function removeStep(index: int): void {
        const updated = steps.slice();
        updated.splice(index, 1);
        steps = updated;
    }

    function moveStep(index: int, displacement: int): void {
        const reordered = steps.slice();
        const step = reordered.splice(index, 1)[0];
        reordered.splice(index + displacement, 0, step);
        steps = reordered;
    }

    function isValid(): bool {
        return shortcut.length > 0 && description.text.trim().length > 0
            && steps.length > 0 && steps.every(step =>
            step.type === "event" ? step.name.trim().length > 0 : step.argv[0].length > 1 && step.argv[0].startsWith("/"));
    }

    function save(): void {
        savingAttempted = true;
        const action = kind === "sequence" ? { type: "sequence", steps: steps } : steps[0];
        atlas.saveBinding(targetProfile, bindingId, shortcut, description.text.trim(),
                          application.text.trim(), action);
    }

    Connections {
        target: editor.atlas
        function onBindingSaved() {
            if (editor.opened)
                editor.close();
        }
    }

    onClosed: capture.stop()

    contentItem: ColumnLayout {
        spacing: 14

        ScrollView {
            id: scroll
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(form.implicitHeight, editor.availableHeight - 65)
            clip: true
            contentWidth: availableWidth
            ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

            ColumnLayout {
                id: form
                width: scroll.availableWidth
                spacing: 12

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8

                    KeyCaps {
                        visible: editor.shortcut.length > 0
                        sequence: editor.shortcut
                        highlighted: true
                        large: true
                    }
                    AppText {
                        visible: editor.shortcut.length === 0
                        text: "No shortcut recorded"
                        secondary: true
                    }
                    Item { Layout.fillWidth: true }
                    CaptureButton {
                        id: capture
                        objectName: "editorCapture"
                        keyFormatter: editor.keyFormatter
                        enabled: !editor.atlas.busy
                        onCaptured: sequence => { editor.shortcut = sequence; }
                    }
                }

                AppText {
                    visible: capture.recording
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    secondary: true
                    text: capture.hint || "Recording in this window. Press Escape to cancel."
                }

                KeyboardDeck {
                    visible: capture.recording || editor.shortcut.length > 0
                    Layout.fillWidth: true
                    sequence: editor.shortcut
                    recording: capture.recording
                }

                AppText { text: "Description"; secondary: true }
                SheetField {
                    id: description
                    objectName: "bindingDescription"
                    Layout.fillWidth: true
                    placeholderText: "Name this binding"
                    Accessible.name: "Binding description"
                }

                AppText {
                    text: "Application scope"
                    secondary: true
                }
                SheetField {
                    id: application
                    objectName: "bindingAppScope"
                    Layout.fillWidth: true
                    placeholderText: "Optional application ID"
                    Accessible.name: "Application scope"
                }
                AppText {
                    visible: application.text.length > 0
                    Layout.fillWidth: true
                    text: "Application-scoped bindings can be tested manually in this desktop app."
                    secondary: true
                    wrapMode: Text.Wrap
                }

                AppText { text: "Action"; secondary: true }
                PickList {
                    id: actionType
                    objectName: "bindingActionType"
                    Layout.fillWidth: true
                    Accessible.name: "Action type"
                    textRole: "label"
                    valueRole: "type"
                    model: [
                        { label: "Launch application", type: "launch" },
                        { label: "Run command", type: "command" },
                        { label: "Send notification", type: "event" },
                        { label: "Run sequence", type: "sequence" }
                    ]
                    currentIndex: indexOfValue(editor.kind)
                    onActivated: editor.changeKind(currentValue)
                }

                Repeater {
                    model: editor.steps.length

                    Panel {
                        id: stepPanel
                        required property int index

                        Layout.fillWidth: true
                        implicitHeight: stepForm.implicitHeight + 20

                        StepEditor {
                            id: stepForm
                            anchors.fill: parent
                            anchors.margins: 10
                            value: editor.steps[stepPanel.index] || editor.newStep("launch")
                            position: editor.kind === "sequence" ? stepPanel.index : -1
                            removable: editor.steps.length > 1
                            canMoveUp: stepPanel.index > 0
                            canMoveDown: stepPanel.index < editor.steps.length - 1
                            onChanged: value => editor.updateStep(stepPanel.index, value)
                            onRemoveRequested: editor.removeStep(stepPanel.index)
                            onMoveRequested: displacement => editor.moveStep(stepPanel.index, displacement)
                        }
                    }
                }

                ActionButton {
                    text: "＋  Add step"
                    visible: editor.kind === "sequence"
                    enabled: editor.steps.length < 12
                    onClicked: editor.steps = editor.steps.concat([editor.newStep("launch")])
                }

                AppText {
                    visible: editor.savingAttempted && editor.atlas.error.length > 0
                    Layout.fillWidth: true
                    text: editor.atlas.error
                    wrapMode: Text.Wrap
                    color: Theme.danger
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }
            ActionButton {
                text: "Cancel"
                variant: "plain"
                enabled: !editor.atlas.busy
                onClicked: editor.close()
            }
            ActionButton {
                objectName: "saveBinding"
                text: "Save binding"
                variant: "accent"
                enabled: editor.isValid() && !editor.atlas.busy && !capture.recording
                onClicked: editor.save()
            }
        }
    }
}
