#pragma once

#include "CliProcess.h"

#include <QUrl>
#include <QVariant>

class AtlasController : public QObject
{
    Q_OBJECT
    Q_PROPERTY(QString executable READ executable NOTIFY executableChanged)
    Q_PROPERTY(QVariantList profiles READ profiles NOTIFY catalogChanged)
    Q_PROPERTY(QString activeProfile READ activeProfile NOTIFY catalogChanged)
    Q_PROPERTY(QVariantMap platform READ platform NOTIFY platformChanged)
    Q_PROPERTY(bool ready READ ready NOTIFY catalogChanged)
    Q_PROPERTY(bool busy READ busy NOTIFY busyChanged)
    Q_PROPERTY(QString error READ error NOTIFY feedbackChanged)
    Q_PROPERTY(QString notice READ notice NOTIFY feedbackChanged)
    Q_PROPERTY(QString lastBackup READ lastBackup NOTIFY lastBackupChanged)

public:
    explicit AtlasController(QString executable, QObject *parent = nullptr);

    QString executable() const;
    QVariantList profiles() const;
    QString activeProfile() const;
    QVariantMap platform() const;
    bool ready() const;
    bool busy() const;
    QString error() const;
    QString notice() const;
    QString lastBackup() const;

    Q_INVOKABLE void refresh();
    Q_INVOKABLE QVariantMap actionFor(const QVariantMap &binding) const;
    Q_INVOKABLE void saveBinding(const QString &profile, const QString &id, const QString &shortcut,
                                 const QString &description, const QString &app, const QVariantMap &action);
    Q_INVOKABLE void removeBinding(const QString &profile, const QString &id, bool confirmed);
    Q_INVOKABLE void runBinding(const QString &profile, const QString &id, const QVariantMap &expectedAction,
                                bool confirmed);
    Q_INVOKABLE void createProfile(const QString &name);
    Q_INVOKABLE void activateProfile(const QString &name);
    Q_INVOKABLE void deleteProfile(const QString &name, bool confirmed);
    Q_INVOKABLE void setFocusProfile(const QString &name, const QString &app);
    Q_INVOKABLE QString localPath(const QUrl &url) const;
    Q_INVOKABLE bool fileExists(const QUrl &url) const;
    Q_INVOKABLE void importFile(const QUrl &url, bool confirmed);
    Q_INVOKABLE void exportFile(const QUrl &url, bool overwrite);
    Q_INVOKABLE void backup();

signals:
    void executableChanged();
    void catalogChanged();
    void platformChanged();
    void busyChanged();
    void feedbackChanged();
    void lastBackupChanged();
    void bindingSaved();

private:
    enum class Operation { Idle, Catalog, Platform, Mutation, SaveBinding, Run, Export, Backup };
    static QString jsonArgument(const QString &option, const QVariantMap &value);
    void start(Operation operation, const QStringList &arguments);
    void mutate(const QStringList &arguments, const QString &message);
    void onResponse(const QJsonObject &response);
    void onFailure(const QString &message);
    void readCatalog();
    void endOperation(const QString &message);
    void setFeedback(QString error, QString notice);

    CliProcess m_cli;
    QVariantList m_profiles;
    QString m_activeProfile;
    QVariantMap m_platform;
    QString m_error;
    QString m_notice;
    QString m_lastBackup;
    QString m_pendingNotice;
    Operation m_operation = Operation::Idle;
    bool m_ready = false;
};
