#include "KeyFormatter.h"

#include <QKeySequence>

bool KeyFormatter::isModifier(int key) const
{
    switch (key) {
    case Qt::Key_Control:
    case Qt::Key_Shift:
    case Qt::Key_Alt:
    case Qt::Key_Meta:
    case Qt::Key_AltGr:
    case Qt::Key_Super_L:
    case Qt::Key_Super_R:
        return true;
    default:
        return false;
    }
}

QString KeyFormatter::format(int key, int modifiers) const
{
    auto keyboardModifiers = Qt::KeyboardModifiers::fromInt(modifiers)
        & (Qt::ControlModifier | Qt::AltModifier | Qt::ShiftModifier | Qt::MetaModifier);
    if (key == Qt::Key_Backtab) {
        key = Qt::Key_Tab;
        keyboardModifiers |= Qt::ShiftModifier;
    }
    const bool functionKey = key >= Qt::Key_F1 && key <= Qt::Key_F35;

    if (key <= 0 || key == Qt::Key_unknown || key == Qt::Key_Escape || isModifier(key)
        || (!keyboardModifiers && !functionKey)) {
        return {};
    }

    return QKeySequence(QKeyCombination(keyboardModifiers, static_cast<Qt::Key>(key)))
        .toString(QKeySequence::PortableText);
}

bool KeyFormatter::matches(const QString &left, const QString &right) const
{
    if (left == right)
        return !left.isEmpty();

    const auto first = QKeySequence::fromString(left, QKeySequence::PortableText);
    const auto second = QKeySequence::fromString(right, QKeySequence::PortableText);
    return first.count() == 1 && first[0].key() != Qt::Key_unknown && first == second;
}
