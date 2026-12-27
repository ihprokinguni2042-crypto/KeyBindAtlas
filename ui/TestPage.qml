import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ScrollView {
    id: page

    required property var atlas
    required property var keyFormatter
    required property var activeBindings
    required property string activeProfile
    property string shortcut: ""
    readonly property var matches: shortcut
        ? activeBindings.filter(binding => keyFormatter.matches(binding.shortcut, shortcut)) : []

    signal runRequested(var binding)

    contentWidth: availableWidth
    clip: true
    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

    onActiveProfileChanged: shortcut = ""
    onVisibleChanged: {
        if (!visible)
            capture.stop();
    }

    ColumnLayout {
        width: page.availableWidth - 3
        spacing: 18

        PageHeading {
            Layout.fillWidth: true
            title: "Test bench"
            description: "Check a key combination against the active profile."
        }

        Panel {
            Layout.fillWidth: true
            implicitHeight: bench.implicitHeight + 34

            ColumnLayout {
                id: bench
                anchors.fill: parent
                anchors.margins: 17
                spacing: 12

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10

                    KeyCaps {
                        visible: page.shortcut.length > 0
                        sequence: page.shortcut
                        highlighted: true
                        large: true
                    }
                    AppText {
                        visible: page.shortcut.length === 0
                        text: "No shortcut recorded"
                        secondary: true
                    }
                    Item { Layout.fillWidth: true }
                    CaptureButton {
                        id: capture
                        objectName: "testCapture"
                        keyFormatter: page.keyFormatter
                        onCaptured: sequence => { page.shortcut = sequence; }
                    }
                }

                AppText {
                    Layout.fillWidth: true
                    text: capture.recording ? capture.hint || "Recording in this window. Press Escape to cancel."
                        : page.shortcut === "" ? "Capture checks the profile without running any action."
                        : page.matches.length === 0 ? "No binding in " + (page.activeProfile || "the active profile") + "."
                        : page.matches.length === 1 ? "1 binding in " + page.activeProfile
                        : page.matches.length + " bindings in " + page.activeProfile
                    secondary: true
                    wrapMode: Text.Wrap
                }

                KeyboardDeck {
                    Layout.fillWidth: true
                    Layout.maximumWidth: 620
                    sequence: page.shortcut
                    recording: capture.recording
                }

                Repeater {
                    model: page.matches

                    Panel {
                        id: match
                        required property var modelData
                        Layout.fillWidth: true
                        implicitHeight: matchContents.implicitHeight + 20

                        ColumnLayout {
                            id: matchContents
                            anchors.fill: parent
                            anchors.margins: 10
                            spacing: 8

                            RowLayout {
                                Layout.fillWidth: true
                                AppText {
                                    Layout.fillWidth: true
                                    text: match.modelData.description || match.modelData.shortcut
                                    font.weight: Font.DemiBold
                                    wrapMode: Text.Wrap
                                }
                                ActionButton {
                                    text: "Run action"
                                    objectName: "testRunAction"
                                    enabled: page.atlas.ready && !page.atlas.busy && !capture.recording
                                    onClicked: page.runRequested(match.modelData)
                                }
                            }

                            AppText {
                                visible: !!match.modelData.app
                                Layout.fillWidth: true
                                text: "Application scope  /  " + (match.modelData.app || "")
                                secondary: true
                                wrapMode: Text.Wrap
                            }

                            ActionPreview {
                                Layout.fillWidth: true
                                action: page.atlas.actionFor(match.modelData)
                            }
                        }
                    }
                }
            }
        }

        Panel {
            Layout.fillWidth: true
            implicitHeight: conflicts.implicitHeight + 30

            ColumnLayout {
                id: conflicts
                anchors.fill: parent
                anchors.margins: 15
                spacing: 8

                AppText {
                    text: "Reported conflicts"
                    font.pixelSize: 19
                    font.weight: Font.DemiBold
                }

                AppText {
                    Layout.fillWidth: true
                    visible: (page.atlas.platform.conflicts || []).length === 0
                    text: page.atlas.platform.conflicts ? "The CLI reported no conflicts."
                                                       : "Conflict information unavailable."
                    secondary: true
                    wrapMode: Text.Wrap
                }

                Repeater {
                    model: page.atlas.platform.conflicts || []

                    AppText {
                        required property var modelData
                        Layout.fillWidth: true
                        text: modelData.shortcut + "  /  " + modelData.profile + "  /  " + modelData.source
                        wrapMode: Text.WrapAnywhere
                    }
                }
            }
        }
    }
}
