import QtCore
import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import QtQml.Models

ApplicationWindow {
    id: root
    objectName: "atlasWindow"

    required property var atlas
    required property var keyFormatter

    width: 1120
    height: 740
    minimumWidth: 560
    minimumHeight: 520
    visible: true
    color: Theme.canvas
    title: "KeyBindAtlas"

    property int selectedPage: 0
    property bool persistAppearance: false
    property bool darkAppearance: false
    onDarkAppearanceChanged: {
        Theme.dark = darkAppearance;
        if (appearancePreferences.item)
            appearancePreferences.item.darkMode = darkAppearance;
    }
    readonly property bool compact: width < 800
    readonly property var navigation: [
        { name: "Bindings", shortName: "Bindings", mark: "⌘" },
        { name: "Profiles", shortName: "Profiles", mark: "▤" },
        { name: "Test bench", shortName: "Test bench", mark: "◎" },
        { name: "Settings", shortName: "Settings", mark: "⚙" }
    ]
    readonly property var activeBindings: (atlas.profiles.find(profile => profile.name === atlas.activeProfile)?.bindings || [])
    readonly property var windowBindings: activeBindings.filter(binding => !binding.app && binding.shortcut)
    readonly property bool dialogsOpen: bindingEditor.visible || confirm.visible || profileDialog.visible || focusDialog.visible
        || importDialog.visible || exportDialog.visible

    palette.window: Theme.panel
    palette.windowText: Theme.text
    palette.base: Theme.canvas
    palette.button: Theme.raised
    palette.buttonText: Theme.text
    palette.highlight: Theme.accent
    palette.highlightedText: Theme.accentInk
    palette.text: Theme.text
    palette.mid: Theme.border
    palette.dark: Theme.sidebar

    function requestRun(binding): void {
        if (!binding || atlas.busy || !atlas.ready)
            return;
        const action = atlas.actionFor(binding);
        if (!action.type)
            return;

        const payload = { profile: atlas.activeProfile, id: binding.id, action: action };
        const label = binding.description ? binding.description + "  /  " + binding.shortcut : binding.shortcut;
        confirm.ask("run", "Review action", label,
                    "Run action", payload, action, false);
    }

    Loader {
        id: appearancePreferences

        active: root.persistAppearance
        sourceComponent: Settings {
            category: "Appearance"
            property bool darkMode: false
        }
        onLoaded: root.darkAppearance = item.darkMode
    }

    RowLayout {
        anchors.fill: parent
        spacing: 0

        Rectangle {
            visible: !root.compact
            Layout.preferredWidth: 205
            Layout.fillHeight: true
            color: Theme.sidebar

            Rectangle {
                anchors.top: parent.top
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                width: 1
                color: Theme.border
            }

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                spacing: 7

                RowLayout {
                    Layout.fillWidth: true
                    Layout.topMargin: 6
                    Layout.bottomMargin: 23
                    spacing: 10

                    AtlasMark {}
                    AppText {
                        text: "KeyBindAtlas"
                        font.pixelSize: 18
                        font.weight: Font.DemiBold
                    }
                    Item { Layout.fillWidth: true }
                }

                Repeater {
                    model: root.navigation

                    ItemDelegate {
                        id: nav
                        required property var modelData
                        required property int index
                        Layout.fillWidth: true
                        height: 44
                        leftPadding: 12
                        hoverEnabled: true
                        highlighted: root.selectedPage === index
                        objectName: "nav" + index
                        Accessible.name: modelData.name
                        onClicked: root.selectedPage = index

                        contentItem: RowLayout {
                            spacing: 10
                            AppText {
                                text: nav.modelData.mark
                                color: nav.highlighted ? Theme.accent : Theme.muted
                                font.pixelSize: 16
                                Layout.preferredWidth: 18
                                horizontalAlignment: Text.AlignHCenter
                                Accessible.ignored: true
                            }
                            AppText {
                                Layout.fillWidth: true
                                text: nav.modelData.name
                                font.weight: nav.highlighted ? Font.DemiBold : Font.Normal
                                elide: Text.ElideRight
                            }
                        }

                        background: Rectangle {
                            radius: 7
                            color: nav.highlighted ? Theme.accentPanel : nav.hovered ? Theme.hover : "transparent"
                            border.color: nav.visualFocus ? Theme.focus : "transparent"

                            Rectangle {
                                width: 2
                                height: 19
                                anchors.left: parent.left
                                anchors.verticalCenter: parent.verticalCenter
                                color: Theme.accent
                                radius: 1
                                visible: nav.highlighted
                            }
                        }
                    }
                }

                Item { Layout.fillHeight: true }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.border
                }
                AppText {
                    Layout.topMargin: 7
                    text: "Shortcut scope"
                    secondary: true
                    font.pixelSize: 12
                }
                AppText {
                    Layout.bottomMargin: 4
                    Layout.fillWidth: true
                    text: "This window"
                    color: Theme.accent
                    elide: Text.ElideRight
                }
            }
        }

        ColumnLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.leftMargin: root.compact ? 16 : 28
            Layout.rightMargin: root.compact ? 16 : 28
            Layout.topMargin: root.compact ? 13 : 25
            Layout.bottomMargin: root.compact ? 13 : 22
            spacing: 12

            RowLayout {
                Layout.fillWidth: true
                visible: root.compact
                spacing: 4

                AtlasMark {
                    Layout.rightMargin: 8
                    Layout.preferredWidth: 43
                    Layout.preferredHeight: 33
                }

                Repeater {
                    model: root.navigation

                    ActionButton {
                        required property var modelData
                        required property int index
                        objectName: "compactNav" + index
                        Layout.fillWidth: true
                        text: modelData.shortName
                        variant: root.selectedPage === index ? "accent" : "plain"
                        onClicked: root.selectedPage = index
                    }
                }
            }

            StackLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                currentIndex: root.selectedPage

                BindingsPage {
                    id: bindingPage
                    objectName: "bindingsPage"
                    atlas: root.atlas
                    bindings: root.activeBindings
                    activeProfile: root.atlas.activeProfile
                    onAddRequested: bindingEditor.edit(root.atlas.activeProfile, null)
                    onEditRequested: binding => bindingEditor.edit(root.atlas.activeProfile, binding)
                    onRunRequested: binding => root.requestRun(binding)
                    onRemoveRequested: binding => confirm.ask("remove", "Delete binding",
                        "Delete " + (binding.description || binding.shortcut) + " from " + root.atlas.activeProfile + "?",
                        "Delete binding", { profile: root.atlas.activeProfile, id: binding.id }, null, true)
                }

                ProfilesPage {
                    atlas: root.atlas
                    onCreateRequested: {
                        profileName.text = "";
                        profileDialog.open();
                    }
                    onFocusRequested: profile => {
                        focusDialog.profileName = profile.name;
                        profileFocusField.text = profile.focus_app || "";
                        focusDialog.open();
                    }
                    onDeleteRequested: profile => confirm.ask("deleteProfile", "Delete profile",
                        "Delete " + profile.name + " and its saved bindings?", "Delete profile", profile.name, null, true)
                }

                TestPage {
                    atlas: root.atlas
                    keyFormatter: root.keyFormatter
                    activeProfile: root.atlas.activeProfile
                    activeBindings: root.activeBindings
                    onRunRequested: binding => root.requestRun(binding)
                }

                SettingsPage {
                    atlas: root.atlas
                    darkAppearance: root.darkAppearance
                    onAppearanceRequested: dark => { root.darkAppearance = dark; }
                    onImportRequested: importDialog.open()
                    onExportRequested: exportDialog.open()
                }
            }

            Panel {
                Layout.fillWidth: true
                implicitHeight: feedback.implicitHeight + 15
                visible: root.atlas.busy || !!feedback.text
                border.color: root.atlas.error ? Theme.dangerBorder : Theme.border

                AppText {
                    id: feedback
                    objectName: "operationFeedback"
                    anchors.fill: parent
                    anchors.margins: 8
                    text: root.atlas.error
                        ? [root.atlas.notice, root.atlas.error].filter(Boolean).join(" ")
                        : root.atlas.notice || (root.atlas.busy ? "Working…" : "")
                    color: root.atlas.error ? Theme.danger : Theme.muted
                    wrapMode: Text.WrapAnywhere
                    maximumLineCount: 3
                    elide: Text.ElideRight
                }
            }
        }
    }

    Instantiator {
        model: root.windowBindings

        delegate: Shortcut {
            required property var modelData
            sequence: modelData.shortcut
            context: Qt.WindowShortcut
            autoRepeat: false
            enabled: root.selectedPage === 0 && root.active && !root.dialogsOpen && !bindingPage.searching
                && root.atlas.ready && !root.atlas.busy
            onActivated: root.requestRun(modelData)
        }
    }

    BindingEditor {
        id: bindingEditor
        objectName: "bindingEditor"
        atlas: root.atlas
        keyFormatter: root.keyFormatter
        anchors.centerIn: Overlay.overlay
        width: Math.min(root.width - 24, 600)
        height: Math.min(root.height - 28, 700)
    }

    ConfirmSheet {
        id: confirm
        objectName: "confirmationSheet"
        anchors.centerIn: Overlay.overlay
        width: Math.min(root.width - 24, 560)
        height: action ? Math.min(root.height - 28, 460) : 235

        onApproved: (operation, payload) => {
            switch (operation) {
            case "run":
                root.atlas.runBinding(payload.profile, payload.id, payload.action, true);
                break;
            case "remove":
                root.atlas.removeBinding(payload.profile, payload.id, true);
                break;
            case "deleteProfile":
                root.atlas.deleteProfile(payload, true);
                break;
            case "import":
                root.atlas.importFile(payload, true);
                break;
            case "overwrite":
                root.atlas.exportFile(payload, true);
                break;
            }
        }
    }

    SheetDialog {
        id: profileDialog
        objectName: "profileDialog"
        title: "New profile"
        anchors.centerIn: Overlay.overlay
        width: Math.min(root.width - 24, 410)
        onOpened: profileName.forceActiveFocus(Qt.PopupFocusReason)

        contentItem: ColumnLayout {
            spacing: 13

            SheetField {
                id: profileName
                objectName: "profileName"
                Layout.fillWidth: true
                placeholderText: "Profile name"
                Accessible.name: "Profile name"
            }

            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                ActionButton {
                    text: "Cancel"
                    variant: "plain"
                    onClicked: profileDialog.close()
                }
                ActionButton {
                    objectName: "createProfile"
                    text: "Create"
                    variant: "accent"
                    enabled: profileName.text.trim().length > 0 && !root.atlas.busy
                    onClicked: {
                        root.atlas.createProfile(profileName.text.trim());
                        profileDialog.close();
                    }
                }
            }
        }
    }

    SheetDialog {
        id: focusDialog
        property string profileName: ""
        title: "Profile focus rule"
        anchors.centerIn: Overlay.overlay
        width: Math.min(root.width - 24, 465)
        onOpened: profileFocusField.forceActiveFocus(Qt.PopupFocusReason)

        contentItem: ColumnLayout {
            spacing: 13

            AppText {
                Layout.fillWidth: true
                text: "Profile  /  " + focusDialog.profileName
                wrapMode: Text.Wrap
                font.weight: Font.DemiBold
            }

            AppText {
                Layout.fillWidth: true
                text: "This rule stores an application ID for compatible desktop adapters. Leave it blank to clear the rule."
                secondary: true
                wrapMode: Text.Wrap
            }

            SheetField {
                id: profileFocusField
                Layout.fillWidth: true
                placeholderText: "Application ID"
                Accessible.name: "Application ID"
            }

            RowLayout {
                Layout.fillWidth: true
                Item { Layout.fillWidth: true }
                ActionButton {
                    text: "Cancel"
                    variant: "plain"
                    onClicked: focusDialog.close()
                }
                ActionButton {
                    text: "Save"
                    variant: "accent"
                    enabled: !root.atlas.busy
                    onClicked: {
                        root.atlas.setFocusProfile(focusDialog.profileName, profileFocusField.text.trim());
                        focusDialog.close();
                    }
                }
            }
        }
    }

    FileDialog {
        id: importDialog
        title: "Import KeyBindAtlas configuration"
        fileMode: FileDialog.OpenFile
        nameFilters: ["JSON files (*.json)", "All files (*)"]
        onAccepted: confirm.ask("import", "Import configuration",
            "Replace the saved profiles and bindings with the contents of " + root.atlas.localPath(selectedFile) + "?",
            "Import and replace", selectedFile, null, true)
    }

    FileDialog {
        id: exportDialog
        title: "Export KeyBindAtlas configuration"
        fileMode: FileDialog.SaveFile
        defaultSuffix: "json"
        nameFilters: ["JSON files (*.json)"]
        options: FileDialog.DontConfirmOverwrite
        onAccepted: {
            if (root.atlas.fileExists(selectedFile)) {
                confirm.ask("overwrite", "Replace file", "Replace " + root.atlas.localPath(selectedFile) + "?",
                            "Replace file", selectedFile, null, true);
            } else {
                root.atlas.exportFile(selectedFile, false);
            }
        }
    }
}
