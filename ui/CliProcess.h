#pragma once

#include <QJsonObject>
#include <QObject>
#include <QProcess>
#include <QTimer>

class CliProcess : public QObject
{
    Q_OBJECT
public:
    explicit CliProcess(QString executable, QObject *parent = nullptr);
    ~CliProcess() override;

    static QString locateExecutable();
    QString executable() const;
    bool start(const QStringList &arguments, int timeoutMs);

signals:
    void executableChanged();
    void succeeded(const QJsonObject &response);
    void failed(const QString &message);

private:
    void consumeOutput();
    void finish(int exitCode, QProcess::ExitStatus exitStatus);
    void fail(const QString &message);
    void reset();

    QProcess m_process;
    QTimer m_deadline;
    QString m_executable;
    QByteArray m_stdout;
    QByteArray m_stderr;
    QString m_stopReason;
    bool m_busy = false;
};
