use std::collections::HashSet;
use std::fmt;

use anyhow::{Result, bail, ensure};
use xkeysym::Keysym;

pub const SHIFT: u8 = 1;
pub const CTRL: u8 = 4;
pub const ALT: u8 = 8;
pub const META: u8 = 64;

const MODIFIERS: [(u8, &str, &str, i32); 4] = [
    (CTRL, "Ctrl", "CTRL", 0x0400_0000),
    (ALT, "Alt", "ALT", 0x0800_0000),
    (SHIFT, "Shift", "SHIFT", 0x0200_0000),
    (META, "Meta", "LOGO", 0x1000_0000),
];

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Shortcut {
    pub mods: u8,
    pub key: Key,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Key {
    Symbol(char),
    Function(u8),
    Named(&'static str, &'static str, u32, i32),
}

const NAMED_KEYS: [Key; 24] = [
    Key::Named("Space", "space", 0x20, 0x20),
    Key::Named("Esc", "Escape", 0xff1b, 0x0100_0000),
    Key::Named("Tab", "Tab", 0xff09, 0x0100_0001),
    Key::Named("Backtab", "ISO_Left_Tab", 0xfe20, 0x0100_0002),
    Key::Named("Backspace", "BackSpace", 0xff08, 0x0100_0003),
    Key::Named("Return", "Return", 0xff0d, 0x0100_0004),
    Key::Named("Enter", "KP_Enter", 0xff8d, 0x0100_0005),
    Key::Named("Ins", "Insert", 0xff63, 0x0100_0006),
    Key::Named("Del", "Delete", 0xffff, 0x0100_0007),
    Key::Named("Pause", "Pause", 0xff13, 0x0100_0008),
    Key::Named("Print", "Print", 0xff61, 0x0100_0009),
    Key::Named("SysReq", "Sys_Req", 0xff15, 0x0100_000a),
    Key::Named("Clear", "Clear", 0xff0b, 0x0100_000b),
    Key::Named("Home", "Home", 0xff50, 0x0100_0010),
    Key::Named("End", "End", 0xff57, 0x0100_0011),
    Key::Named("Left", "Left", 0xff51, 0x0100_0012),
    Key::Named("Up", "Up", 0xff52, 0x0100_0013),
    Key::Named("Right", "Right", 0xff53, 0x0100_0014),
    Key::Named("Down", "Down", 0xff54, 0x0100_0015),
    Key::Named("PgUp", "Prior", 0xff55, 0x0100_0016),
    Key::Named("PgDown", "Next", 0xff56, 0x0100_0017),
    Key::Named("Menu", "Menu", 0xff67, 0x0100_0055),
    Key::Named("Help", "Help", 0xff6a, 0x0100_0058),
    Key::Named("ScrollLock", "Scroll_Lock", 0xff14, 0x0100_0026),
];

fn modifier(name: &str) -> Option<u8> {
    match name.to_ascii_lowercase().as_str() {
        "ctrl" | "control" | "primary" => Some(CTRL),
        "alt" | "mod1" => Some(ALT),
        "shift" => Some(SHIFT),
        "meta" | "super" | "logo" | "win" | "mod4" => Some(META),
        _ => None,
    }
}

impl Shortcut {
    pub fn parse(text: &str) -> Result<Self> {
        ensure!(text.len() <= 100, "Shortcut is too long");
        ensure!(
            !text.chars().any(char::is_control),
            "Shortcut contains a control character"
        );
        let mut mods = 0;
        let mut rest = text.trim();
        while let Some((prefix, suffix)) = rest.split_once('+') {
            if rest == "+" {
                break;
            }
            let Some(bit) = modifier(prefix.trim()) else {
                bail!("Invalid modifier or multi-key sequence");
            };
            ensure!(mods & bit == 0, "A modifier appears more than once");
            mods |= bit;
            rest = suffix.trim();
        }
        Self::from_parts(mods, rest)
    }

    pub fn from_parts(mods: u8, key: &str) -> Result<Self> {
        ensure!(
            mods & !(CTRL | ALT | SHIFT | META) == 0,
            "Unsupported modifier"
        );
        let key = Key::parse(key)?;
        ensure!(
            mods != 0 || matches!(key, Key::Function(_)),
            "A shortcut needs a modifier or a function key"
        );
        if matches!(key, Key::Named("Backtab", ..)) {
            return Ok(Self {
                mods: mods | SHIFT,
                key: Key::parse("Tab")?,
            });
        }
        Ok(Self { mods, key })
    }

    pub fn portal_trigger(&self) -> String {
        let mut parts = MODIFIERS
            .iter()
            .filter(|(bit, _, _, _)| self.mods & bit != 0)
            .map(|(_, _, portal, _)| (*portal).to_owned())
            .collect::<Vec<_>>();
        parts.push(self.key.portal_name());
        parts.join("+")
    }

    pub fn qt_combination(&self) -> i32 {
        MODIFIERS
            .iter()
            .filter(|(bit, _, _, _)| self.mods & bit != 0)
            .fold(self.key.qt_code(), |code, (_, _, _, qt)| code | qt)
    }

    pub fn from_gtk(mut text: &str) -> Option<Self> {
        let mut mods = 0;
        while let Some(modifier_name) = text.strip_prefix('<') {
            let (name, rest) = modifier_name.split_once('>')?;
            mods |= modifier(name)?;
            text = rest;
        }
        Self::from_parts(mods, text).ok()
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (bit, name, _, _) in MODIFIERS {
            if self.mods & bit != 0 {
                write!(f, "{name}+")?;
            }
        }
        match self.key {
            Key::Symbol(ch) => write!(f, "{ch}"),
            Key::Function(number) => write!(f, "F{number}"),
            Key::Named(name, ..) => f.write_str(name),
        }
    }
}

impl Key {
    fn parse(name: &str) -> Result<Self> {
        let name = match name.to_ascii_lowercase().as_str() {
            "escape" => "Esc",
            "insert" => "Ins",
            "delete" => "Del",
            "pageup" | "page_up" => "PgUp",
            "pagedown" | "page_down" => "PgDown",
            _ => name,
        };
        if let Some(key) = NAMED_KEYS.iter().find(|key| {
            matches!(key, Self::Named(qt, xkb, ..) if name.eq_ignore_ascii_case(qt) || name.eq_ignore_ascii_case(xkb))
        }) {
            return Ok(key.clone());
        }
        let mut chars = name.chars();
        if let (Some(ch), None) = (chars.next(), chars.next())
            && !ch.is_whitespace()
            && !ch.is_control()
            && Keysym::from_char(ch) != Keysym::NoSymbol
        {
            let mut upper = ch.to_uppercase();
            let uppercase = upper.next().unwrap_or(ch);
            return Ok(Self::Symbol(
                if upper.next().is_none() && uppercase.to_lowercase().eq(ch.to_lowercase()) {
                    uppercase
                } else {
                    ch
                },
            ));
        }
        let upper = name.to_ascii_uppercase();
        if let Some(number) = upper.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
            && (1..=35).contains(&number)
        {
            return Ok(Self::Function(number));
        }
        let symbol = PUNCTUATION
            .iter()
            .find(|(_, xkb)| name.eq_ignore_ascii_case(xkb))
            .map(|(ch, _)| *ch);
        if let Some(ch) = symbol {
            return Ok(Self::Symbol(ch));
        }
        bail!("Unsupported key name: {name}");
    }

    pub fn keysyms(&self) -> HashSet<u32> {
        match *self {
            Self::Named(_, _, keysym, _) => HashSet::from([keysym]),
            Self::Function(number) => HashSet::from([0xffbd + u32::from(number)]),
            Self::Symbol(ch) => {
                let mut keysyms = HashSet::from([Keysym::from_char(ch).raw()]);
                let mut lowercase = ch.to_lowercase();
                if let (Some(lower), None) = (lowercase.next(), lowercase.next()) {
                    keysyms.insert(Keysym::from_char(lower).raw());
                }
                keysyms
            }
        }
    }

    fn portal_name(&self) -> String {
        match *self {
            Self::Named(_, xkb, ..) => xkb.to_owned(),
            Self::Function(number) => format!("F{number}"),
            Self::Symbol(ch) if ch.is_ascii_alphanumeric() => ch.to_string(),
            Self::Symbol(ch) => PUNCTUATION
                .iter()
                .find(|(punctuation, _)| *punctuation == ch)
                .map(|(_, xkb)| (*xkb).to_owned())
                .unwrap_or_else(|| format!("U{:04X}", u32::from(ch))),
        }
    }

    fn qt_code(&self) -> i32 {
        match *self {
            Self::Named(.., qt) => qt,
            Self::Function(number) => 0x0100_002f + i32::from(number),
            Self::Symbol(ch) => ch as i32,
        }
    }
}

const PUNCTUATION: [(char, &str); 32] = [
    ('!', "exclam"),
    ('"', "quotedbl"),
    ('#', "numbersign"),
    ('$', "dollar"),
    ('%', "percent"),
    ('&', "ampersand"),
    ('\'', "apostrophe"),
    ('(', "parenleft"),
    (')', "parenright"),
    ('*', "asterisk"),
    ('+', "plus"),
    (',', "comma"),
    ('-', "minus"),
    ('.', "period"),
    ('/', "slash"),
    (':', "colon"),
    (';', "semicolon"),
    ('<', "less"),
    ('=', "equal"),
    ('>', "greater"),
    ('?', "question"),
    ('@', "at"),
    ('[', "bracketleft"),
    ('\\', "backslash"),
    (']', "bracketright"),
    ('^', "asciicircum"),
    ('_', "underscore"),
    ('`', "grave"),
    ('{', "braceleft"),
    ('|', "bar"),
    ('}', "braceright"),
    ('~', "asciitilde"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_qt_xkb_and_desktop_spellings() {
        let shortcut = Shortcut::parse("Super+Shift+Control+k").unwrap();
        assert_eq!(shortcut.to_string(), "Ctrl+Shift+Meta+K");
        assert_eq!(shortcut.portal_trigger(), "CTRL+SHIFT+LOGO+K");
        assert_eq!(shortcut.qt_combination(), 0x1600_004b);
        assert_eq!(
            Shortcut::from_gtk("<Primary><Super><Shift>k"),
            Some(shortcut)
        );
        assert_eq!(
            Shortcut::parse("Ctrl++").unwrap().portal_trigger(),
            "CTRL+plus"
        );
        assert_eq!(Shortcut::parse("Alt+ş").unwrap().to_string(), "Alt+Ş");
        assert_eq!(
            Shortcut::parse("Ctrl+Backtab").unwrap().to_string(),
            "Ctrl+Shift+Tab"
        );
        assert!(Shortcut::parse("F35").is_ok());
        assert!(Shortcut::parse("Ctrl+K, Ctrl+A").is_err());
        assert!(Shortcut::parse("CTRL+ctrl+A").is_err());
        assert!(Shortcut::parse("Ctrl+\u{1b}").is_err());
        assert!(Shortcut::parse("A").is_err());
    }
}
