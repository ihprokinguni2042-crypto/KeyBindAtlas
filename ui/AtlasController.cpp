#include "AtlasController.h"

#include <QDir>
#include <QFileInfo>
#include <QJsonArray>
#include <QJsonDocument>

#include <utility>

namespace {
constexpr int queryTimeoutMs = 15'000;
constexpr int actionTimeoutMs = 420'000;
}

AtlasController::AtlasController(QString executable, QObject *parent)
    : QObject(parent), m_cli(std::move(executable))
{
    connect(&m_cli, &CliProcess::executableChanged, this, &AtlasController::executableChanged);
    connect(&m_cli, &CliProcess::succeeded, this, &AtlasController::onResponse);
    connect(&m_cli, &CliProcess::failed, this, &AtlasController::onFailure);
}

QString AtlasController::executable() const { return m_cli.executable(); }
QVariantList AtlasController::profiles() const { return m_profiles; }
QString AtlasController::activeProfile() const { return m_activeProfile; }
QVariantMap AtlasController::platform() const { return m_platform; }
bool AtlasController::ready() const { return m_ready; }
bool AtlasController::busy() const { return m_operation != Operation::Idle; }
QString AtlasController::error() const { return m_error; }
QString AtlasController::notice() const { return m_notice; }
QString AtlasController::lastBackup() const { return m_lastBackup; }

QString AtlasController::jsonArgument(const QString &option, const QVariantMap &value)
{
    return option + u'=' + QString::fromUtf8(QJsonDocument::fromVariant(value).toJson(QJsonDocument::Compact));
}

void AtlasController::refresh()
{
    if (!busy())
        readCatalog();
}

QVariantMap AtlasController::actionFor(const QVariantMap &binding) const
{
    const QVariantMap action = binding.value(QStringLiteral("action")).toMap();
    if (!action.isEmpty())
        return action;

    if (binding.value(QStringLiteral("argv")).toList().isEmpty())
        return {};

    return {{QStringLiteral("type"), QStringLiteral("command")},
            {QStringLiteral("argv"), binding.value(QStringLiteral("argv"))}};
}

void AtlasController::saveBinding(const QString &profile, const QString &id, const QString &shortcut,
                                  const QString &description, const QString &app, const QVariantMap &action)
{
    if (busy() || !ready() || profile.isEmpty() || shortcut.isEmpty() || action.isEmpty())
        return;

    QStringList arguments{QStringLiteral("bind"), profile, shortcut,
                          QStringLiteral("--description=") + description,
                          jsonArgument(QStringLiteral("--action-json"), action)};
    if (!id.isEmpty())
        arguments << QStringLiteral("--replace") << id;
    if (!app.isEmpty())
        arguments.append(QStringLiteral("--app=") + app);

    start(Operation::SaveBinding, arguments);
}

void AtlasController::removeBinding(const QString &profile, const QString &id, bool confirmed)
{
    if (confirmed)
        mutate({QStringLiteral("unbind"), profile, id, QStringLiteral("--confirm")}, tr("Binding deleted."));
}

void AtlasController::runBinding(const QString &profile, const QString &id, const QVariantMap &expectedAction,
                                 bool confirmed)
{
    if (!confirmed || busy() || !ready() || profile.isEmpty() || id.isEmpty() || expectedAction.isEmpty())
        return;

    start(Operation::Run, {QStringLiteral("run"), profile, id,
                           jsonArgument(QStringLiteral("--expected-action"), expectedAction),
                           QStringLiteral("--confirm")});
}

void AtlasController::createProfile(const QString &name)
{
    mutate({QStringLiteral("profile"), QStringLiteral("create"), name}, tr("Profile created."));
}

void AtlasController::activateProfile(const QString &name)
{
    mutate({QStringLiteral("profile"), QStringLiteral("activate"), name}, tr("Profile activated."));
}

void AtlasController::deleteProfile(const QString &name, bool confirmed)
{
    if (confirmed) {
        mutate({QStringLiteral("profile"), QStringLiteral("delete"), name, QStringLiteral("--confirm")},
               tr("Profile deleted."));
    }
}

void AtlasController::setFocusProfile(const QString &name, const QString &app)
{
    mutate({QStringLiteral("profile"), QStringLiteral("focus"), name,
            app.isEmpty() ? QStringLiteral("--clear") : app}, tr("Profile focus rule saved."));
}

QString AtlasController::localPath(const QUrl &url) const
{
    if (!url.isLocalFile())
        return {};
    const QString path = url.toLocalFile();
    return QDir::isAbsolutePath(path) ? path : QString();
}

bool AtlasController::fileExists(const QUrl &url) const
{
    const QFileInfo file(localPath(url));
    return file.exists() || file.isSymLink();
}

void AtlasController::importFile(const QUrl &url, bool confirmed)
{
    const QString path = localPath(url);
    if (confirmed && !path.isEmpty()) {
        mutate({QStringLiteral("import"), path, QStringLiteral("--confirm")},
               tr("Profiles and bindings imported."));
    }
}

void AtlasController::exportFile(const QUrl &url, bool overwrite)
{
    const QString path = localPath(url);
    if (path.isEmpty() || busy() || !ready())
        return;

    QStringList arguments{QStringLiteral("export"), path};
    if (overwrite)
        arguments.append(QStringLiteral("--overwrite"));
    start(Operation::Export, arguments);
}

void AtlasController::backup()
{
    if (!busy() && ready())
        start(Operation::Backup, {QStringLiteral("backup")});
}

void AtlasController::start(Operation operation, const QStringList &arguments)
{
    const bool wasBusy = busy();
    m_operation = operation;
    if (!wasBusy) {
        setFeedback({}, {});
        emit busyChanged();
    }
    m_cli.start(arguments, operation == Operation::Run ? actionTimeoutMs : queryTimeoutMs);
}

void AtlasController::mutate(const QStringList &arguments, const QString &message)
{
    if (busy() || !ready())
        return;
    m_pendingNotice = message;
    start(Operation::Mutation, arguments);
}

void AtlasController::onResponse(const QJsonObject &response)
{
    switch (m_operation) {
    case Operation::Catalog: {
        const QJsonValue profiles = response.value(QStringLiteral("profiles"));
        if (!profiles.isArray()) {
            onFailure(tr("The CLI catalog response is missing its profiles."));
            return;
        }
        m_profiles = profiles.toArray().toVariantList();
        m_activeProfile = response.value(QStringLiteral("active_profile")).toString();
        m_ready = true;
        emit catalogChanged();
        start(Operation::Platform, {QStringLiteral("status")});
        return;
    }
    case Operation::Platform:
        m_platform = response.toVariantMap();
        emit platformChanged();
        endOperation(m_pendingNotice);
        return;
    case Operation::SaveBinding:
        emit bindingSaved();
        m_pendingNotice = tr("Binding saved.");
        readCatalog();
        return;
    case Operation::Mutation:
        readCatalog();
        return;
    case Operation::Run:
        endOperation(response.value(QStringLiteral("message")).toString(tr("Action completed.")));
        return;
    case Operation::Export:
        endOperation(tr("Configuration exported."));
        return;
    case Operation::Backup:
        m_lastBackup = response.value(QStringLiteral("path")).toString();
        if (m_lastBackup.isEmpty()) {
            onFailure(tr("The CLI backup response did not include the backup file path."));
            return;
        }
        emit lastBackupChanged();
        endOperation(tr("Backup created."));
        return;
    case Operation::Idle:
        return;
    }
}

void AtlasController::onFailure(const QString &message)
{
    if (m_operation == Operation::Catalog && m_ready) {
        m_ready = false;
        emit catalogChanged();
    }
    if (m_operation == Operation::Platform) {
        m_platform.clear();
        emit platformChanged();
    }
    const QString savedNotice = std::exchange(m_pendingNotice, {});
    m_operation = Operation::Idle;
    setFeedback(message, savedNotice);
    emit busyChanged();
}

void AtlasController::readCatalog()
{
    start(Operation::Catalog, {QStringLiteral("list")});
}

void AtlasController::endOperation(const QString &message)
{
    const QString completion = message;
    m_pendingNotice.clear();
    m_operation = Operation::Idle;
    setFeedback({}, completion);
    emit busyChanged();
}

void AtlasController::setFeedback(QString error, QString notice)
{
    m_error = std::move(error);
    m_notice = std::move(notice);
    emit feedbackChanged();
}
