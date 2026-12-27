#include "CliProcess.h"

#include <QCoreApplication>
#include <QDir>
#include <QFileInfo>
#include <QJsonDocument>
#include <QStandardPaths>

#include <utility>

namespace {
constexpr qsizetype maxResponseBytes = 8 * 1024 * 1024;
constexpr qsizetype maxDiagnosticBytes = 16 * 1024;

QString executableFile(const QString &path)
{
    const QFileInfo file(path);
    return file.isFile() && file.isExecutable() ? file.absoluteFilePath() : QString();
}

QString cargoExecutable(const QDir &directory)
{
    // A working directory is eligible only when it looks like the application's source tree.
    if (!directory.exists(QStringLiteral("Cargo.toml"))
        || !directory.exists(QStringLiteral("ui/Main.qml"))) {
        return {};
    }
    for (const auto &relative : {QStringLiteral("target/release/keybindatlas"),
                                 QStringLiteral("target/debug/keybindatlas")}) {
        const QString candidate = executableFile(directory.filePath(relative));
        if (!candidate.isEmpty())
            return candidate;
    }
    return {};
}
}

CliProcess::CliProcess(QString executable, QObject *parent)
    : QObject(parent), m_executable(std::move(executable))
{
    m_deadline.setSingleShot(true);
    connect(&m_deadline, &QTimer::timeout, this, [this] {
        m_stopReason = tr("The KeyBindAtlas CLI did not respond before the time limit.");
        m_process.kill();
    });
    connect(&m_process, &QProcess::started, &m_process, &QProcess::closeWriteChannel);
    connect(&m_process, &QProcess::readyReadStandardOutput, this, &CliProcess::consumeOutput);
    connect(&m_process, &QProcess::readyReadStandardError, this, &CliProcess::consumeOutput);
    connect(&m_process, &QProcess::finished, this, &CliProcess::finish);
    connect(&m_process, &QProcess::errorOccurred, this, [this](QProcess::ProcessError error) {
        if (error == QProcess::FailedToStart)
            fail(tr("The KeyBindAtlas CLI could not start. %1").arg(m_process.errorString()));
    });
}

CliProcess::~CliProcess()
{
    m_process.disconnect(this);
}

QString CliProcess::locateExecutable()
{
    const QString override = qEnvironmentVariable("KEYBINDATLAS_CLI");
    if (!override.isEmpty())
        return QDir::isAbsolutePath(override) ? executableFile(override) : QString();

    QDir appDirectory(QCoreApplication::applicationDirPath());
    const QString adjacent = executableFile(appDirectory.filePath(QStringLiteral("keybindatlas")));
    if (!adjacent.isEmpty())
        return adjacent;

    if (appDirectory.cdUp()) {
        const QString inParent = cargoExecutable(appDirectory);
        if (!inParent.isEmpty())
            return inParent;
    }
    return QStandardPaths::findExecutable(QStringLiteral("keybindatlas"));
}

QString CliProcess::executable() const
{
    return m_executable;
}

bool CliProcess::start(const QStringList &arguments, int timeoutMs)
{
    if (m_busy)
        return false;
    if (m_executable.isEmpty()) {
        m_executable = locateExecutable();
        if (m_executable.isEmpty()) {
            emit failed(tr("KeyBindAtlas CLI unavailable. Build the Rust CLI or install it on PATH."));
            return false;
        }
        emit executableChanged();
    }

    m_busy = true;
    m_deadline.start(timeoutMs);
    m_process.start(m_executable, arguments, QIODevice::ReadWrite);
    return true;
}

void CliProcess::consumeOutput()
{
    const QByteArray standardOutput = m_process.readAllStandardOutput();
    const QByteArray standardError = m_process.readAllStandardError();
    if (!m_busy || !m_stopReason.isEmpty())
        return;

    m_stderr += standardError.left(maxDiagnosticBytes - m_stderr.size());
    if (m_stdout.size() + standardOutput.size() > maxResponseBytes) {
        m_stopReason = tr("The CLI response exceeded the desktop application's size limit.");
        m_process.kill();
        return;
    }
    m_stdout += standardOutput;
}

void CliProcess::finish(int exitCode, QProcess::ExitStatus exitStatus)
{
    if (!m_busy)
        return;
    consumeOutput();
    if (!m_stopReason.isEmpty()) {
        fail(m_stopReason);
        return;
    }
    if (exitStatus != QProcess::NormalExit || exitCode != 0) {
        const QString error = QString::fromUtf8(m_stderr).trimmed();
        fail(error.isEmpty() ? tr("The KeyBindAtlas CLI failed with exit code %1.").arg(exitCode)
                             : error);
        return;
    }

    QJsonParseError parseError;
    const QJsonDocument response = QJsonDocument::fromJson(m_stdout, &parseError);
    if (!response.isObject() || parseError.error != QJsonParseError::NoError) {
        fail(tr("The KeyBindAtlas CLI returned an invalid JSON response."));
        return;
    }
    reset();
    emit succeeded(response.object());
}

void CliProcess::fail(const QString &message)
{
    const QString failure = message;
    reset();
    emit failed(failure);
}

void CliProcess::reset()
{
    m_deadline.stop();
    m_stdout.clear();
    m_stderr.clear();
    m_stopReason.clear();
    m_busy = false;
}
