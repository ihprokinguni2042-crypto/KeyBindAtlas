#pragma once

#include <QObject>
#include <QString>

class KeyFormatter : public QObject
{
    Q_OBJECT
public:
    using QObject::QObject;
    Q_INVOKABLE QString format(int key, int modifiers) const;
    Q_INVOKABLE bool matches(const QString &left, const QString &right) const;
    Q_INVOKABLE bool isModifier(int key) const;
};
