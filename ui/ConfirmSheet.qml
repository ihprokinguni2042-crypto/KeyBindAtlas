import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

SheetDialog {
    id: sheet

    property string message: ""
    property string actionLabel: ""
    property string pendingOperation: ""
    property var payload: null
    property var action: null
    property bool dangerous: false
    signal approved(string operation, var payload)

    function ask(operation: string, heading: string, message: string, button: string,
                 payload, action, dangerous: bool): void {
        pendingOperation = operation;
        title = heading;
        sheet.message = message;
        actionLabel = button;
        sheet.payload = payload;
        sheet.action = action;
        sheet.dangerous = dangerous;
        details.contentItem.contentY = 0;
        open();
    }

    onOpened: cancelButton.forceActiveFocus(Qt.PopupFocusReason)

    contentItem: ColumnLayout {
        spacing: 15

        ScrollView {
            id: details
            Layout.fillWidth: true
            Layout.preferredHeight: Math.min(body.implicitHeight, sheet.availableHeight - 60)
            contentWidth: availableWidth
            clip: true
            ScrollBar.horizontal.policy: ScrollBar.AlwaysOff

            ColumnLayout {
                id: body
                width: details.availableWidth - 2
                spacing: 12

                AppText {
                    Layout.fillWidth: true
                    text: sheet.message
                    wrapMode: Text.WrapAnywhere
                }

                ActionPreview {
                    Layout.fillWidth: true
                    action: sheet.action
                    visible: !!sheet.action
                }
            }
        }

        RowLayout {
            Layout.fillWidth: true
            Item { Layout.fillWidth: true }

            ActionButton {
                id: cancelButton
                text: "Cancel"
                variant: "plain"
                onClicked: sheet.close()
            }
            ActionButton {
                objectName: "confirmOperation"
                text: sheet.actionLabel
                variant: sheet.dangerous ? "danger" : "accent"
                onClicked: {
                    sheet.approved(sheet.pendingOperation, sheet.payload);
                    sheet.close();
                }
            }
        }
    }
}
