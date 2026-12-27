#include "AtlasController.h"
#include "KeyFormatter.h"

#include <cstdio>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlError>
#include <QQuickStyle>
#include <QTimer>

int main(int argc, char **argv)
{
    QGuiApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("KeyBindAtlas"));
    QCoreApplication::setApplicationName(QStringLiteral("KeyBindAtlas"));
    QCoreApplication::setApplicationVersion(QStringLiteral("0.1.0"));
    QQuickStyle::setStyle(QStringLiteral("Basic"));

    const bool smoke = app.arguments().contains(QStringLiteral("--smoke-test"));
    AtlasController controller(smoke ? QString() : CliProcess::locateExecutable());
    KeyFormatter keyFormatter;

    QQmlApplicationEngine engine;
    bool warned = false;
    if (smoke) {
        engine.setOutputWarningsToStandardError(false);
        QObject::connect(&engine, &QQmlApplicationEngine::warnings, &app,
                         [&warned](const QList<QQmlError> &warnings) {
            warned = true;
            for (const QQmlError &warning : warnings)
                std::fprintf(stderr, "%s\n", qPrintable(warning.toString()));
        });
    }
    engine.setInitialProperties({{QStringLiteral("atlas"), QVariant::fromValue(&controller)},
                                 {QStringLiteral("keyFormatter"), QVariant::fromValue(&keyFormatter)},
                                 {QStringLiteral("persistAppearance"), !smoke}});
    engine.loadFromModule(QStringLiteral("KeyBindAtlas"), QStringLiteral("Main"));
    if (engine.rootObjects().isEmpty()) {
        std::fputs("KeyBindAtlas could not load its Qt Quick window.\n", stderr);
        return 1;
    }

    if (smoke) {
        QTimer::singleShot(500, &app, [&app, &warned] { app.exit(warned ? 1 : 0); });
    } else {
        QTimer::singleShot(0, &controller, &AtlasController::refresh);
    }

    return app.exec();
}
