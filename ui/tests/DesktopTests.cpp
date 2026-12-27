#include "AtlasController.h"
#include "KeyFormatter.h"

#include <QColor>
#include <QFile>
#include <QGuiApplication>
#include <QMap>
#include <QQmlApplicationEngine>
#include <QQmlError>
#include <QQuickItem>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QScopeGuard>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTest>

namespace {
QString makeExecutable(const QTemporaryDir &directory, const QString &filename, const QByteArray &source)
{
    QFile file(directory.filePath(filename));
    if (!file.open(QIODevice::WriteOnly))
        return {};
    if (file.write(source) != source.size()
        || !file.setPermissions(QFile::ReadOwner | QFile::WriteOwner | QFile::ExeOwner)) {
        return {};
    }
    return file.fileName();
}

QVariantMap action(const QString &type, const QStringList &argv)
{
    return {{QStringLiteral("type"), type}, {QStringLiteral("argv"), argv}};
}

QQuickItem *findVisualItem(QQuickItem *parent, const QString &name)
{
    if (parent->objectName() == name)
        return parent;
    for (QQuickItem *child : parent->childItems()) {
        if (QQuickItem *descendant = findVisualItem(child, name))
            return descendant;
    }
    return nullptr;
}

QQuickItem *readyButton(QQuickWindow *window, const char *name)
{
    auto *button = findVisualItem(window->contentItem(), QString::fromLatin1(name));
    return button && button->isVisible() && button->isEnabled() && button->width() > 0
        && button->height() > 0 ? button : nullptr;
}

bool click(QQuickWindow *window, const char *name)
{
    auto *button = readyButton(window, name);
    if (!button)
        return false;
    const QPointF center = button->mapToScene(QPointF(button->width() / 2, button->height() / 2));
    QTest::mouseClick(window, Qt::LeftButton, Qt::NoModifier, center.toPoint());
    return true;
}
}

class DesktopTests : public QObject
{
    Q_OBJECT

private slots:
    void initTestCase();
    void formatsPortableKeys();
    void runsCliWithLiteralArguments();
    void reportsCliFailures();
    void checksShortcutAndRequiresApproval();
    void usesRealCliInIsolatedDirectory();
};

void DesktopTests::initTestCase()
{
    QQuickStyle::setStyle(QStringLiteral("Basic"));
}

void DesktopTests::formatsPortableKeys()
{
    KeyFormatter formatter;
    QCOMPARE(formatter.format(Qt::Key_K, Qt::ControlModifier | Qt::AltModifier), QStringLiteral("Ctrl+Alt+K"));
    QCOMPARE(formatter.format(Qt::Key_F8, Qt::NoModifier), QStringLiteral("F8"));
    QCOMPARE(formatter.format(Qt::Key_Plus, Qt::ControlModifier), QStringLiteral("Ctrl++"));
    QVERIFY(formatter.format(Qt::Key_K, Qt::NoModifier).isEmpty());
    QVERIFY(formatter.format(Qt::Key_Escape, Qt::ControlModifier).isEmpty());
    QVERIFY(formatter.isModifier(Qt::Key_Control));
    QVERIFY(formatter.matches(QStringLiteral("Meta+Ctrl+K"), QStringLiteral("Ctrl+Meta+K")));
    QVERIFY(!formatter.matches(QStringLiteral("Ctrl+K"), QStringLiteral("Ctrl+L")));
    QCOMPARE(formatter.format(Qt::Key_Backtab, Qt::AltModifier), QStringLiteral("Alt+Shift+Tab"));
    QVERIFY(formatter.format(Qt::Key_Control, Qt::ControlModifier).isEmpty());
}

void DesktopTests::runsCliWithLiteralArguments()
{
    const QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const QString fixture = makeExecutable(directory, QStringLiteral("literal-cli"), R"SH(#!/bin/sh
[ "$#" = 1 ] && [ "$1" = 'a name; $(exit 80) *' ] || exit 7
printf '%s\n' '{"literal":true}'
)SH");
    QVERIFY(!fixture.isEmpty());

    CliProcess cli(fixture);
    QSignalSpy success(&cli, &CliProcess::succeeded);
    QSignalSpy failure(&cli, &CliProcess::failed);
    QVERIFY(cli.start({QStringLiteral("a name; $(exit 80) *")}, 1'000));
    QVERIFY(!cli.start({QStringLiteral("unexpected concurrent call")}, 1'000));
    QTRY_COMPARE(success.count(), 1);
    QCOMPARE(failure.count(), 0);
    QVERIFY(qvariant_cast<QJsonObject>(success.takeFirst().at(0)).value(QStringLiteral("literal")).toBool());
}

void DesktopTests::reportsCliFailures()
{
    const QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const QString fixture = makeExecutable(directory, QStringLiteral("failure-cli"), R"SH(#!/bin/sh
if [ "$1" = exit ]; then
    printf '%s\n' 'The binding is invalid.' >&2
    exit 3
fi
if [ "$1" = timeout ]; then
    exec sleep 10
fi
printf '%s\n' '{"unexpected":true}' 'extra text'
)SH");
    QVERIFY(!fixture.isEmpty());

    CliProcess cli(fixture);
    QSignalSpy failure(&cli, &CliProcess::failed);
    QVERIFY(cli.start({QStringLiteral("exit")}, 1'000));
    QTRY_COMPARE(failure.count(), 1);
    QCOMPARE(failure.takeFirst().at(0).toString(), QStringLiteral("The binding is invalid."));
    QVERIFY(cli.start({QStringLiteral("invalid-json")}, 1'000));
    QTRY_COMPARE(failure.count(), 1);
    QVERIFY(failure.takeFirst().at(0).toString().contains(QStringLiteral("invalid JSON")));
    QVERIFY(cli.start({QStringLiteral("timeout")}, 30));
    QTRY_COMPARE(failure.count(), 1);
    QVERIFY(failure.takeFirst().at(0).toString().contains(QStringLiteral("time limit")));
}

void DesktopTests::checksShortcutAndRequiresApproval()
{
    const QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const QString fixture = makeExecutable(directory, QStringLiteral("qml-cli"), R"SH(#!/bin/sh
case "$1" in
    list)
        printf '%s\n' '{"active_profile":"Default","profiles":[{"name":"Default","focus_app":null,"bindings":[{"id":"fixture","shortcut":"Ctrl+Alt+K","description":"Fixture command","argv":["/tmp/fixture"],"action":{"type":"command","argv":["/tmp/fixture"]},"app":null}]}]}'
        ;;
    status)
        printf '%s\n' '{"session":"unknown","global":"unsupported","application":"unsupported","focus_profiles":"unsupported","adapters":[],"conflicts":[]}'
        ;;
    bind)
        printf '%s\n' "$@" > "${0%/*}/bind-arguments"
        printf '%s\n' '{"message":"Binding saved."}'
        ;;
    run)
        [ "$2" = Default ] && [ "$3" = fixture ] && [ "$5" = --confirm ] || exit 8
        printf '%s' "$4" > "${0%/*}/run-argument"
        printf '%s\n' '{"message":"Test action completed."}'
        ;;
    *)
        exit 9
        ;;
esac
)SH");
    QVERIFY(!fixture.isEmpty());

    AtlasController atlas(fixture);
    KeyFormatter formatter;
    QQmlApplicationEngine engine;
    QList<QQmlError> warnings;
    connect(&engine, &QQmlApplicationEngine::warnings, this,
            [&warnings](const QList<QQmlError> &messages) { warnings.append(messages); });
    engine.setInitialProperties({{QStringLiteral("atlas"), QVariant::fromValue(&atlas)},
                                 {QStringLiteral("keyFormatter"), QVariant::fromValue(&formatter)}});
    engine.loadFromModule(QStringLiteral("KeyBindAtlas"), QStringLiteral("Main"));
    QVERIFY(!engine.rootObjects().isEmpty());
    auto *window = qobject_cast<QQuickWindow *>(engine.rootObjects().constFirst());
    QVERIFY(window);
    QTRY_VERIFY(window->isActive());
    QCOMPARE(window->color(), QColor(QStringLiteral("#f5f3eb")));
    QVERIFY(window->setProperty("darkAppearance", true));
    QTRY_COMPARE(window->color(), QColor(QStringLiteral("#141714")));
    QVERIFY(window->setProperty("darkAppearance", false));
    QTRY_COMPARE(window->color(), QColor(QStringLiteral("#f5f3eb")));

    atlas.refresh();
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.ready(), qPrintable(atlas.error()));

    // At normal window width, the Test bench is reachable with the regular navigation.
    QTRY_VERIFY(readyButton(window, "nav2"));
    QVERIFY(click(window, "nav2"));
    auto *capture = findVisualItem(window->contentItem(), QStringLiteral("testCapture"));
    QVERIFY(capture);
    QTRY_VERIFY(capture->isVisible());
    const auto matchedRun = [&] {
        auto *button = findVisualItem(window->contentItem(), QStringLiteral("testRunAction"));
        return button && button->isVisible();
    };

    QTest::keyClick(window, Qt::Key_K, Qt::ControlModifier | Qt::AltModifier);
    QVERIFY(!matchedRun());
    QTRY_VERIFY(readyButton(window, "testCapture"));
    QVERIFY(click(window, "testCapture"));
    QVERIFY(capture->property("recording").toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QVERIFY(!capture->property("recording").toBool());
    QVERIFY(!matchedRun());

    QTRY_VERIFY(readyButton(window, "testCapture"));
    QVERIFY(click(window, "testCapture"));
    QTest::keyClick(window, Qt::Key_K, Qt::ControlModifier | Qt::AltModifier);
    QTRY_VERIFY(matchedRun());
    QVERIFY(!capture->property("recording").toBool());
    const QString marker = directory.filePath(QStringLiteral("run-argument"));
    QVERIFY(!QFile::exists(marker));

    QTRY_VERIFY(readyButton(window, "testRunAction"));
    QVERIFY(click(window, "testRunAction"));
    QVERIFY(!QFile::exists(marker));
    QTRY_VERIFY(readyButton(window, "confirmOperation"));
    QVERIFY(click(window, "confirmOperation"));
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QFile recordedArgument(marker);
    QVERIFY(recordedArgument.open(QIODevice::ReadOnly));
    QCOMPARE(recordedArgument.readAll(), QByteArray("--expected-action={\"argv\":[\"/tmp/fixture\"],\"type\":\"command\"}"));

    // With bindings visible, window-local registration opens the same confirmation.
    QTRY_VERIFY(readyButton(window, "nav0"));
    QVERIFY(click(window, "nav0"));
    QTest::keyClick(window, Qt::Key_K, Qt::ControlModifier | Qt::AltModifier);
    auto *confirmation = window->findChild<QObject *>(QStringLiteral("confirmationSheet"));
    QVERIFY(confirmation);
    QTRY_VERIFY(confirmation->property("opened").toBool());
    QTest::keyClick(window, Qt::Key_Escape);
    QTRY_VERIFY(!confirmation->property("visible").toBool());

    QTRY_VERIFY(readyButton(window, "newBinding"));
    QVERIFY(click(window, "newBinding"));
    QTRY_VERIFY(readyButton(window, "editorCapture"));
    QVERIFY(click(window, "editorCapture"));
    QTest::keyClick(window, Qt::Key_F7);
    QTRY_VERIFY(readyButton(window, "bindingDescription"));
    QVERIFY(click(window, "bindingDescription"));
    for (const char key : QByteArray("Fixture binding"))
        QTest::keyClick(window, key);
    QTRY_VERIFY(readyButton(window, "executableField"));
    QVERIFY(click(window, "executableField"));
    for (const char key : QByteArray("/tmp/editor-fixture"))
        QTest::keyClick(window, key);
    QTRY_VERIFY(readyButton(window, "saveBinding"));
    QVERIFY(click(window, "saveBinding"));
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QFile bindingArguments(directory.filePath(QStringLiteral("bind-arguments")));
    QVERIFY(bindingArguments.open(QIODevice::ReadOnly));
    const QByteArray bindPayload = bindingArguments.readAll();
    QVERIFY2(bindPayload.contains("Default\nF7\n"), bindPayload.constData());
    QVERIFY2(bindPayload.contains("--action-json={\"argv\":[\"/tmp/editor-fixture\"],\"type\":\"launch\"}"),
             bindPayload.constData());

    QVERIFY2(warnings.isEmpty(), warnings.isEmpty() ? "" : qPrintable(warnings.front().toString()));
}

void DesktopTests::usesRealCliInIsolatedDirectory()
{
    const QString executable = CliProcess::locateExecutable();
    if (executable.isEmpty())
        QSKIP("The separately built Rust CLI was not found.");

    const QTemporaryDir directory;
    QVERIFY(directory.isValid());
    const QString config = directory.filePath(QStringLiteral("config"));
    const QMap<QByteArray, QByteArray> isolatedEnvironment{
        {"KEYBINDATLAS_DATA_DIR", QFile::encodeName(config)},
        {"XDG_SESSION_TYPE", "tty"},
        {"XDG_CURRENT_DESKTOP", "KeyBindAtlasTest"},
        {"DISPLAY", ""},
        {"WAYLAND_DISPLAY", ""},
        {"DBUS_SESSION_BUS_ADDRESS", "unix:path=" + QFile::encodeName(directory.filePath(QStringLiteral("absent-bus")))}
    };
    QMap<QByteArray, QByteArray> originalEnvironment;
    for (auto entry = isolatedEnvironment.cbegin(); entry != isolatedEnvironment.cend(); ++entry) {
        originalEnvironment.insert(entry.key(), qgetenv(entry.key().constData()));
        qputenv(entry.key().constData(), entry.value());
    }
    const auto restoreEnvironment = qScopeGuard([&originalEnvironment] {
        for (auto entry = originalEnvironment.cbegin(); entry != originalEnvironment.cend(); ++entry) {
            if (entry.value().isNull())
                qunsetenv(entry.key().constData());
            else
                qputenv(entry.key().constData(), entry.value());
        }
    });

    // The command only writes to the same isolated test directory.
    const QString fakeProgram = makeExecutable(directory, QStringLiteral("action"), R"SH(#!/bin/sh
printf '%s' "$1" > "$2"
)SH");
    QVERIFY(!fakeProgram.isEmpty());
    const QString marker = directory.filePath(QStringLiteral("result"));
    const QVariantMap expected = action(QStringLiteral("command"),
                                        {fakeProgram, QStringLiteral("literal; * value"), marker});

    AtlasController atlas(executable);
    atlas.refresh();
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.ready(), qPrintable(atlas.error()));
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));

    const QString name = QStringLiteral("Fixture");
    atlas.createProfile(name);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    atlas.activateProfile(name);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QCOMPARE(atlas.activeProfile(), name);

    atlas.saveBinding(name, {}, QStringLiteral("Ctrl+Alt+K"), QStringLiteral("Round trip"), {}, expected);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));

    QVariantMap binding;
    for (const QVariant &profile : atlas.profiles()) {
        const QVariantMap value = profile.toMap();
        if (value.value(QStringLiteral("name")).toString() == name) {
            const QVariantList bindings = value.value(QStringLiteral("bindings")).toList();
            QCOMPARE(bindings.size(), 1);
            binding = bindings.front().toMap();
        }
    }
    const QString id = binding.value(QStringLiteral("id")).toString();
    QVERIFY(!id.isEmpty());
    QCOMPARE(atlas.actionFor(binding).value(QStringLiteral("argv")).toList().size(), 3);
    atlas.runBinding(name, id, expected, false);
    QVERIFY(!atlas.busy());
    QVERIFY(!QFile::exists(marker));

    atlas.runBinding(name, id, action(QStringLiteral("command"), {fakeProgram, QStringLiteral("different"), marker}), true);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY(!atlas.error().isEmpty());
    QVERIFY(!QFile::exists(marker));

    atlas.runBinding(name, id, expected, true);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QFile output(marker);
    QVERIFY(output.open(QIODevice::ReadOnly));
    QCOMPARE(output.readAll(), QByteArray("literal; * value"));

    const QString appendProgram = makeExecutable(directory, QStringLiteral("append"), R"SH(#!/bin/sh
printf '%s\n' "$1" >> "$2"
)SH");
    QVERIFY(!appendProgram.isEmpty());
    const QString tracePath = directory.filePath(QStringLiteral("sequence-trace"));
    const QVariantList steps{action(QStringLiteral("command"), {appendProgram, QStringLiteral("first"), tracePath}),
                             action(QStringLiteral("command"), {appendProgram, QStringLiteral("second"), tracePath})};
    const QVariantMap sequence{{QStringLiteral("type"), QStringLiteral("sequence")},
                               {QStringLiteral("steps"), steps}};
    atlas.saveBinding(name, id, QStringLiteral("Ctrl+Alt+K"), QStringLiteral("Ordered fixture"), {}, sequence);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    atlas.runBinding(name, id, sequence, true);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QFile trace(tracePath);
    QVERIFY(trace.open(QIODevice::ReadOnly));
    QCOMPARE(trace.readAll(), QByteArray("first\nsecond\n"));

    const QUrl exported = QUrl::fromLocalFile(directory.filePath(QStringLiteral("export.json")));
    atlas.exportFile(exported, false);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QVERIFY(QFile::exists(exported.toLocalFile()));

    atlas.backup();
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    QVERIFY(QFile::exists(atlas.lastBackup()));
    QVERIFY(atlas.lastBackup().startsWith(config + u'/'));

    atlas.removeBinding(name, id, true);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    atlas.importFile(exported, true);
    QTRY_VERIFY_WITH_TIMEOUT(!atlas.busy(), 20'000);
    QVERIFY2(atlas.error().isEmpty(), qPrintable(atlas.error()));
    bool restored = false;
    for (const QVariant &profile : atlas.profiles()) {
        const QVariantMap value = profile.toMap();
        if (value.value(QStringLiteral("name")).toString() == name) {
            const QVariantList bindings = value.value(QStringLiteral("bindings")).toList();
            restored = bindings.size() == 1 && bindings.front().toMap().value(QStringLiteral("id")).toString() == id;
        }
    }
    QVERIFY(restored);
}

QTEST_MAIN(DesktopTests)

#include "DesktopTests.moc"
