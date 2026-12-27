import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ScrollView {
    id: page

    required property var atlas
    required property bool darkAppearance
    signal appearanceRequested(bool dark)
    signal importRequested()
    signal exportRequested()

    contentWidth: availableWidth
    clip: true
    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

    function supportLabel(status): string {
        switch (status) {
        case "supported": return "Supported";
        case "approval_required": return "Permission required";
        case "unsupported": return "Unsupported";
        case "unavailable": return "Unavailable";
        default: return "Unknown";
        }
    }

    ColumnLayout {
        width: page.availableWidth - 3
        spacing: 17

        PageHeading {
            Layout.fillWidth: true
            title: "Settings"
            description: "Appearance, configuration, and session capabilities."
        }

        Panel {
            Layout.fillWidth: true
            implicitHeight: appearance.implicitHeight + 24

            RowLayout {
                id: appearance
                anchors.fill: parent
                anchors.margins: 12

                AppText {
                    Layout.fillWidth: true
                    text: "Appearance"
                    font.pixelSize: 17
                    font.weight: Font.DemiBold
                }
                PickList {
                    objectName: "themeSelector"
                    Layout.preferredWidth: 130
                    Accessible.name: "Color theme"
                    model: ["Light", "Dark"]
                    currentIndex: page.darkAppearance ? 1 : 0
                    onActivated: page.appearanceRequested(currentIndex === 1)
                }
            }
        }

        Panel {
            Layout.fillWidth: true
            implicitHeight: storage.implicitHeight + 30

            ColumnLayout {
                id: storage
                anchors.fill: parent
                anchors.margins: 15
                spacing: 9

                AppText {
                    text: "Configuration"
                    font.pixelSize: 19
                    font.weight: Font.DemiBold
                }
                AppText {
                    Layout.fillWidth: true
                    text: "Save a JSON copy, create a timestamped backup, or restore profiles from a file."
                    wrapMode: Text.Wrap
                    secondary: true
                }

                RowLayout {
                    Layout.fillWidth: true
                    spacing: 7

                    ActionButton {
                        objectName: "importJson"
                        text: "Import JSON"
                        enabled: page.atlas.ready && !page.atlas.busy
                        onClicked: page.importRequested()
                    }
                    ActionButton {
                        objectName: "exportJson"
                        text: "Export JSON"
                        enabled: page.atlas.ready && !page.atlas.busy
                        onClicked: page.exportRequested()
                    }
                    ActionButton {
                        objectName: "createBackup"
                        text: "Create backup"
                        enabled: page.atlas.ready && !page.atlas.busy
                        onClicked: page.atlas.backup()
                    }
                    Item { Layout.fillWidth: true }
                }

                AppText {
                    visible: page.atlas.lastBackup.length > 0
                    Layout.fillWidth: true
                    text: "Latest backup  /  " + page.atlas.lastBackup
                    wrapMode: Text.WrapAnywhere
                    secondary: true
                }
            }
        }

        Panel {
            Layout.fillWidth: true
            implicitHeight: capabilities.implicitHeight + 30

            ColumnLayout {
                id: capabilities
                anchors.fill: parent
                anchors.margins: 15
                spacing: 9

                RowLayout {
                    Layout.fillWidth: true
                    AppText {
                        Layout.fillWidth: true
                        text: "Session capabilities"
                        font.pixelSize: 19
                        font.weight: Font.DemiBold
                    }
                    ActionButton {
                        objectName: "refreshCli"
                        text: "Refresh"
                        enabled: !page.atlas.busy
                        onClicked: page.atlas.refresh()
                    }
                }

                AppText {
                    Layout.fillWidth: true
                    text: page.atlas.executable ? page.atlas.executable : "CLI unavailable. Build keybindatlas with Cargo or install it on PATH."
                    color: page.atlas.executable ? Theme.muted : Theme.danger
                    wrapMode: Text.WrapAnywhere
                }

                AppText {
                    Layout.fillWidth: true
                    text: "Session  /  " + (page.atlas.platform.session || "Unknown")
                        + (page.atlas.platform.desktop ? "  /  " + page.atlas.platform.desktop : "")
                    wrapMode: Text.WrapAnywhere
                }

                Repeater {
                    model: [
                        { label: "Desktop-wide shortcuts", status: page.atlas.platform.global },
                        { label: "Application-specific shortcuts", status: page.atlas.platform.application },
                        { label: "Automatic focus profiles", status: page.atlas.platform.focus_profiles }
                    ]

                    RowLayout {
                        id: capability
                        required property var modelData
                        Layout.fillWidth: true

                        AppText {
                            Layout.fillWidth: true
                            text: capability.modelData.label
                            wrapMode: Text.Wrap
                        }
                        AppText {
                            text: page.supportLabel(capability.modelData.status)
                            secondary: true
                            wrapMode: Text.Wrap
                        }
                    }
                }

                AppText {
                    Layout.fillWidth: true
                    text: "This window uses only active-profile shortcuts with no application scope. Editable fields and the test bench pause shortcut activation."
                    secondary: true
                    wrapMode: Text.Wrap
                }

                Repeater {
                    model: page.atlas.platform.adapters || []

                    AppText {
                        required property var modelData
                        Layout.fillWidth: true
                        secondary: true
                        text: modelData.name + "  /  " + page.supportLabel(modelData.support)
                            + (modelData.detail ? "  /  " + modelData.detail : "")
                        wrapMode: Text.WrapAnywhere
                    }
                }
            }
        }
    }
}
