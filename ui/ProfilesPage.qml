import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: page

    required property var atlas
    signal createRequested()
    signal focusRequested(var profile)
    signal deleteRequested(var profile)

    ColumnLayout {
        anchors.fill: parent
        spacing: 18

        RowLayout {
            Layout.fillWidth: true
            spacing: 14

            PageHeading {
                Layout.fillWidth: true
                title: "Profiles"
                description: "Switch between collections of shortcuts."
            }

            ActionButton {
                text: "＋  New profile"
                objectName: "newProfile"
                variant: "accent"
                enabled: page.atlas.ready && !page.atlas.busy
                onClicked: page.createRequested()
            }
        }

        Panel {
            Layout.fillHeight: true
            Layout.fillWidth: true

            ListView {
                anchors.fill: parent
                anchors.margins: 1
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                model: page.atlas.profiles
                ScrollBar.vertical: ScrollBar {}

                delegate: Item {
                    id: row
                    required property var modelData
                    readonly property bool active: modelData.name === page.atlas.activeProfile

                    width: ListView.view.width
                    height: 75

                    Rectangle {
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.bottom: parent.bottom
                        height: 1
                        color: Theme.border
                    }

                    RowLayout {
                        anchors.fill: parent
                        anchors.leftMargin: 14
                        anchors.rightMargin: 12
                        spacing: 7

                        Rectangle {
                            Layout.preferredWidth: 8
                            Layout.preferredHeight: 8
                            Layout.rightMargin: 3
                            radius: 4
                            color: row.active ? Theme.accent : Theme.border
                            Accessible.ignored: true
                        }

                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 3
                            AppText {
                                Layout.fillWidth: true
                                text: row.modelData.name
                                font.weight: Font.DemiBold
                                elide: Text.ElideRight
                            }
                            AppText {
                                Layout.fillWidth: true
                                text: (row.modelData.bindings?.length || 0) + " bindings"
                                    + (row.modelData.focus_app ? "  /  " + row.modelData.focus_app : "")
                                secondary: true
                                font.pixelSize: 12
                                elide: Text.ElideRight
                            }
                        }

                        ActionButton {
                            text: row.active ? "Active" : "Activate"
                            enabled: !row.active && !row.modelData.focus_app && !page.atlas.busy && page.atlas.ready
                            Accessible.description: row.modelData.focus_app ? "Clear the focus rule to activate this profile manually." : ""
                            Accessible.name: row.active ? "Active profile" : "Activate " + row.modelData.name
                            onClicked: page.atlas.activateProfile(row.modelData.name)
                        }
                        ActionButton {
                            text: "Focus rule"
                            variant: "plain"
                            enabled: !row.active && !page.atlas.busy && page.atlas.ready
                            Accessible.description: row.active ? "Activate another profile to edit this focus rule." : ""
                            Accessible.name: "Focus rule for " + row.modelData.name
                            onClicked: page.focusRequested(row.modelData)
                        }
                        ActionButton {
                            text: "Delete"
                            variant: "danger"
                            enabled: !row.active && !page.atlas.busy && page.atlas.ready
                            Accessible.name: "Delete " + row.modelData.name
                            onClicked: page.deleteRequested(row.modelData)
                        }
                    }
                }
            }

            AppText {
                anchors.centerIn: parent
                width: parent.width - 32
                horizontalAlignment: Text.AlignHCenter
                text: page.atlas.ready ? "No profiles" : "Check the CLI connection in Settings."
                visible: page.atlas.profiles.length === 0
                secondary: true
                wrapMode: Text.Wrap
            }
        }
    }
}
