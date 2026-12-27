import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: page

    required property var atlas
    required property var bindings
    required property string activeProfile
    readonly property bool searching: search.activeFocus
    readonly property bool showKeyboard: width >= 620 && height >= 540
    property string currentId: ""
    readonly property var selectedBinding: filtered.find(binding => binding.id === currentId) || null
    readonly property var filtered: {
        const term = search.text.trim().toLowerCase();
        const type = filter.model[filter.currentIndex]?.type || "";
        return page.bindings.filter(binding => {
            const action = atlas.actionFor(binding);
            const fields = [binding.description, binding.shortcut, binding.app, JSON.stringify(action)];
            const typeMatches = !type || action.type === type;
            return typeMatches && (!term || fields.some(value => value && value.toLowerCase().includes(term)));
        });
    }

    signal addRequested()
    signal editRequested(var binding)
    signal runRequested(var binding)
    signal removeRequested(var binding)

    onActiveProfileChanged: currentId = ""

    function actionLabel(type: string): string {
        switch (type) {
        case "launch": return "Application";
        case "command": return "Command";
        case "event": return "Event";
        case "sequence": return "Sequence";
        default: return "Unknown";
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 18

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            PageHeading {
                Layout.fillWidth: true
                title: "Bindings"
                description: page.activeProfile.length > 0 ? "Active profile  /  " + page.activeProfile
                                                          : "Create a profile to start managing shortcuts."
            }

            ActionButton {
                objectName: "newBinding"
                text: "＋  New binding"
                variant: "accent"
                enabled: page.atlas.ready && !page.atlas.busy && page.activeProfile.length > 0
                onClicked: page.addRequested()
            }
        }

        RowLayout {
            Layout.fillWidth: true
            spacing: 9

            SheetField {
                id: search
                objectName: "bindingSearch"
                Layout.fillWidth: true
                placeholderText: "Search bindings"
                Accessible.name: "Search bindings"
            }

            PickList {
                id: filter
                objectName: "bindingTypeFilter"
                Layout.preferredWidth: 146
                Layout.preferredHeight: 40
                Accessible.name: "Filter by action type"
                textRole: "label"
                model: [
                    { label: "All types", type: "" },
                    { label: "Applications", type: "launch" },
                    { label: "Commands", type: "command" },
                    { label: "Events", type: "event" },
                    { label: "Sequences", type: "sequence" }
                ]
            }

            AppText {
                text: page.filtered.length === 1 ? "1 binding" : page.filtered.length + " bindings"
                secondary: true
                visible: page.width >= 660
                Layout.leftMargin: 4
            }
        }

        Panel {
            Layout.fillWidth: true
            Layout.fillHeight: true

            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 1
                spacing: 0

                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 38
                    Layout.leftMargin: 14
                    Layout.rightMargin: 14
                    spacing: 12
                    AppText {
                        text: "Shortcut"
                        secondary: true
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        Layout.preferredWidth: page.width >= 660 ? 212 : 172
                    }
                    AppText {
                        text: "Action"
                        secondary: true
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        Layout.fillWidth: true
                    }
                    AppText {
                        text: "Type"
                        secondary: true
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                        Layout.preferredWidth: 110
                        visible: page.width >= 600
                    }
                }

                Rectangle {
                    Layout.fillWidth: true
                    height: 1
                    color: Theme.border
                }

                ListView {
                    id: bindingList
                    objectName: "bindingList"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    model: page.filtered
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    ScrollBar.vertical: ScrollBar {}

                    delegate: ItemDelegate {
                        id: row
                        required property var modelData

                        width: ListView.view.width
                        height: 54
                        horizontalPadding: 14
                        hoverEnabled: true
                        highlighted: page.currentId === modelData.id
                        Accessible.name: modelData.shortcut + " " + (modelData.description || page.actionLabel(page.atlas.actionFor(modelData).type))
                        onClicked: page.currentId = modelData.id

                        contentItem: RowLayout {
                            spacing: 12

                            Item {
                                clip: true
                                Layout.preferredWidth: page.width >= 660 ? 212 : 172
                                Layout.fillHeight: true

                                KeyCaps {
                                    anchors.verticalCenter: parent.verticalCenter
                                    sequence: row.modelData.shortcut
                                    highlighted: row.highlighted
                                }
                            }

                            AppText {
                                Layout.fillWidth: true
                                text: row.modelData.description || page.actionLabel(page.atlas.actionFor(row.modelData).type)
                                elide: Text.ElideRight
                            }

                            AppText {
                                text: page.actionLabel(page.atlas.actionFor(row.modelData).type)
                                secondary: true
                                elide: Text.ElideRight
                                Layout.preferredWidth: 110
                                visible: page.width >= 600
                            }
                        }

                        background: Rectangle {
                            color: row.highlighted ? Theme.accentPanel : row.hovered ? Theme.hover : Theme.panel
                            border.color: row.visualFocus ? Theme.focus : "transparent"

                            Rectangle {
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.bottom: parent.bottom
                                height: 1
                                color: Theme.border
                            }
                        }
                    }
                }
            }

            ColumnLayout {
                anchors.centerIn: parent
                width: Math.min(parent.width - 30, 350)
                visible: page.filtered.length === 0
                spacing: 10

                AppText {
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: !page.atlas.ready ? "Waiting for the CLI" : page.bindings.length ? "No matching bindings" : "No bindings yet"
                    font.pixelSize: 19
                    font.weight: Font.DemiBold
                    wrapMode: Text.Wrap
                }
                AppText {
                    Layout.fillWidth: true
                    horizontalAlignment: Text.AlignHCenter
                    text: !page.atlas.ready ? "Check the CLI connection in Settings."
                        : page.bindings.length ? "Change the search or action type."
                        : "Create a binding to pair a shortcut with an action."
                    secondary: true
                    wrapMode: Text.Wrap
                }
            }
        }

        Panel {
            visible: page.showKeyboard || page.selectedBinding !== null
            Layout.fillWidth: true
            implicitHeight: selectionActions.implicitHeight + 24

            RowLayout {
                id: selectionActions
                anchors.fill: parent
                anchors.margins: 12
                spacing: 16

                KeyboardDeck {
                    visible: page.showKeyboard
                    sequence: page.selectedBinding?.shortcut || ""
                    Layout.preferredWidth: Math.min(440, page.width * 0.55)
                    Layout.alignment: Qt.AlignVCenter
                }

                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 9

                    AppText {
                        Layout.fillWidth: true
                        text: page.selectedBinding?.description || "Keyboard preview"
                        elide: Text.ElideRight
                        font.pixelSize: 16
                        font.weight: Font.DemiBold
                    }

                    AppText {
                        visible: page.selectedBinding === null
                        Layout.fillWidth: true
                        text: page.bindings.length > 0 ? "Select a binding to see its keys."
                                                       : "Record a shortcut to see its keys."
                        wrapMode: Text.Wrap
                        secondary: true
                    }

                    KeyCaps {
                        visible: page.selectedBinding !== null
                        highlighted: true
                        sequence: page.selectedBinding?.shortcut || ""
                    }

                    RowLayout {
                        visible: page.selectedBinding !== null
                        Layout.fillWidth: true
                        spacing: 6

                        ActionButton {
                            text: "Edit"
                            objectName: "editBinding"
                            enabled: page.selectedBinding !== null && !page.atlas.busy
                            onClicked: page.editRequested(page.selectedBinding)
                        }
                        ActionButton {
                            text: "Run"
                            objectName: "runBinding"
                            variant: "accent"
                            enabled: page.selectedBinding !== null && !page.atlas.busy
                            onClicked: page.runRequested(page.selectedBinding)
                        }
                        ActionButton {
                            text: "Delete"
                            objectName: "removeBinding"
                            variant: "danger"
                            enabled: page.selectedBinding !== null && !page.atlas.busy
                            onClicked: page.removeRequested(page.selectedBinding)
                        }
                        Item { Layout.fillWidth: true }
                    }
                }
            }
        }
    }
}
