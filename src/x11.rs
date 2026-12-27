use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xkb::{self, ConnectionExt as _};
use x11rb::protocol::xproto::{self, ConnectionExt as _};
use x11rb::rust_connection::RustConnection;
use xkeysym::Keysym;

use crate::runtime::Registration;
use crate::shortcut::{ALT, CTRL, META, SHIFT, Shortcut};

const DEVICE: xkb::DeviceSpec = 0x0100; // XkbUseCoreKbd

pub fn probe() -> (bool, Option<String>, bool) {
    let Ok(connection) = Native::connect() else {
        return (false, None, false);
    };
    let focus = connection.ewmh_supported().unwrap_or(false);
    (
        connection.supports_xkb().unwrap_or(false),
        connection.layout().ok().flatten(),
        focus,
    )
}

pub fn i3_socket() -> Option<PathBuf> {
    let connection = Native::connect().ok()?;
    let atom = connection.atom("I3_SOCKET_PATH").ok()??;
    let value = connection
        .property(connection.root, atom, xproto::AtomEnum::STRING, 1024)
        .ok()?;
    let path = String::from_utf8(value.value).ok()?;
    let path = PathBuf::from(path.trim_end_matches('\0'));
    path.is_absolute().then_some(path)
}

struct Native {
    connection: RustConnection,
    root: xproto::Window,
}

impl Native {
    fn connect() -> Result<Self> {
        let (connection, screen) =
            x11rb::connect(None).context("Could not connect to the X11 display")?;
        let root = connection.setup().roots[screen].root;
        Ok(Self { connection, root })
    }

    fn supports_xkb(&self) -> Result<bool> {
        Ok(self.connection.xkb_use_extension(1, 0)?.reply()?.supported)
    }

    fn group(&self) -> Result<usize> {
        Ok(usize::from(u8::from(
            self.connection.xkb_get_state(DEVICE)?.reply()?.group,
        )))
    }

    fn atom(&self, name: &str) -> Result<Option<xproto::Atom>> {
        let atom = self
            .connection
            .intern_atom(true, name.as_bytes())?
            .reply()?
            .atom;
        Ok((atom != 0).then_some(atom))
    }

    fn property(
        &self,
        window: xproto::Window,
        name: xproto::Atom,
        kind: xproto::AtomEnum,
        length: u32,
    ) -> Result<xproto::GetPropertyReply> {
        Ok(self
            .connection
            .get_property(false, window, name, kind, 0, length)?
            .reply()?)
    }

    fn layout(&self) -> Result<Option<String>> {
        if !self.supports_xkb()? {
            return Ok(None);
        }
        let group = self.group()?;
        let names = self
            .connection
            .xkb_get_names(DEVICE, xkb::NameDetail::GROUP_NAMES)?
            .reply()?;
        let Some(group_name_bit) = 1_u8.checked_shl(group as u32) else {
            return Ok(None);
        };
        let group_bits = u8::from(names.group_names);
        if group_bits & group_name_bit == 0 {
            return Ok(None);
        }
        let index = (group_bits & (group_name_bit - 1)).count_ones() as usize;
        let atom = names
            .value_list
            .groups
            .and_then(|groups| groups.get(index).copied());
        if let Some(atom) = atom.filter(|atom| *atom != 0) {
            let data = self.connection.get_atom_name(atom)?.reply()?.name;
            return Ok(String::from_utf8(data).ok().filter(|name| !name.is_empty()));
        }
        Ok(None)
    }

    fn ewmh_supported(&self) -> Result<bool> {
        let (Some(supported), Some(active)) = (
            self.atom("_NET_SUPPORTED")?,
            self.atom("_NET_ACTIVE_WINDOW")?,
        ) else {
            return Ok(false);
        };
        let value = self.property(self.root, supported, xproto::AtomEnum::ATOM, 4096)?;
        Ok(value
            .value32()
            .is_some_and(|mut atoms| atoms.any(|atom| atom == active)))
    }

    fn focused_app(&self) -> Result<Option<String>> {
        let Some(active) = self.atom("_NET_ACTIVE_WINDOW")? else {
            return Ok(None);
        };
        let property = self.property(self.root, active, xproto::AtomEnum::WINDOW, 1)?;
        let Some(window) = property
            .value32()
            .and_then(|mut windows| windows.next())
            .filter(|window| *window != 0)
        else {
            return Ok(None);
        };
        let property = self.property(
            window,
            xproto::AtomEnum::WM_CLASS.into(),
            xproto::AtomEnum::STRING,
            128,
        )?;
        let mut names = property.value.split(|byte| *byte == 0);
        let instance = names.next().filter(|name| !name.is_empty());
        let class = names.next().filter(|name| !name.is_empty());
        Ok(class
            .or(instance)
            .map(|value| String::from_utf8_lossy(value).into_owned()))
    }

    fn keymap(&self, group: usize) -> Result<Keymap> {
        let map = self
            .connection
            .xkb_get_map(
                DEVICE,
                xkb::MapPart::KEY_SYMS,
                xkb::MapPart::default(),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                xkb::VMod::default(),
                0,
                0,
                0,
                0,
                0,
                0,
            )?
            .reply()?;
        let keys = map
            .map
            .syms_rtrn
            .context("The XKB server did not return a key map")?;
        let group_keys: Vec<_> = keys
            .iter()
            .enumerate()
            .filter_map(|(index, key)| {
                let code = map.first_key_sym.checked_add(u8::try_from(index).ok()?)?;
                let pair = group_symbols(key, group)?;
                Some((code, pair))
            })
            .collect();
        let modifiers = self.connection.get_modifier_mapping()?.reply()?;
        let count = usize::from(modifiers.keycodes_per_modifier());
        ensure!(count > 0, "Keyboard has no modifier mapping");
        let modifier_for = |symbols: &[Keysym]| -> u8 {
            modifiers
                .keycodes
                .chunks_exact(count)
                .enumerate()
                .fold(0, |mask, (slot, codes)| {
                    let found = codes
                        .iter()
                        .filter_map(|code| code.checked_sub(map.first_key_sym))
                        .filter_map(|index| keys.get(usize::from(index)))
                        .any(|key| {
                            key.syms
                                .iter()
                                .any(|symbol| symbols.contains(&Keysym::new(*symbol)))
                        });
                    if found { mask | (1u8 << slot) } else { mask }
                })
        };
        let alt = modifier_for(&[Keysym::Alt_L, Keysym::Alt_R]);
        let super_mod = modifier_for(&[Keysym::Super_L, Keysym::Super_R]);
        let meta = if super_mod != 0 {
            super_mod
        } else {
            modifier_for(&[Keysym::Meta_L, Keysym::Meta_R])
        };
        let locks = modifier_for(&[
            Keysym::Caps_Lock,
            Keysym::Shift_Lock,
            Keysym::Num_Lock,
            Keysym::Scroll_Lock,
        ]);
        let mut lock_states = vec![0];
        for slot in (0..8)
            .map(|index| 1u8 << index)
            .filter(|bit| locks & bit != 0)
        {
            lock_states.extend(
                lock_states
                    .clone()
                    .into_iter()
                    .map(|existing| existing | slot),
            );
        }
        Ok(Keymap {
            keys: group_keys,
            lock_states,
            alt,
            meta,
        })
    }
}

fn group_symbols(key: &xkb::KeySymMap, group: usize) -> Option<[u32; 2]> {
    let groups = usize::from(key.group_info & 0x0f);
    let width = usize::from(key.width);
    if groups == 0 || width == 0 {
        return None;
    }
    let group = if group < groups {
        group
    } else {
        match key.group_info & 0xc0 {
            0x40 => groups - 1,
            0x80 => usize::from((key.group_info & 0x30) >> 4).min(groups - 1),
            _ => group % groups,
        }
    };
    let start = group * width;
    let base = *key.syms.get(start)?;
    let shifted = if width > 1 {
        *key.syms.get(start + 1)?
    } else {
        base
    };
    Some([base, shifted])
}

struct Keymap {
    keys: Vec<(u8, [u32; 2])>,
    lock_states: Vec<u8>,
    alt: u8,
    meta: u8,
}

impl Keymap {
    fn combinations(&self, shortcut: &Shortcut) -> Vec<(u8, u8)> {
        let possible_bits = |present, mask: u8| {
            if present {
                (0..8)
                    .map(|index| 1u8 << index)
                    .filter(|bit| mask & bit != 0)
                    .collect::<Vec<_>>()
            } else {
                vec![0]
            }
        };
        let alt = possible_bits(shortcut.mods & ALT != 0, self.alt);
        let meta = possible_bits(shortcut.mods & META != 0, self.meta);
        let primary_mods = shortcut.mods & (CTRL | SHIFT);
        let keysyms = shortcut.key.keysyms();
        let mut combinations = Vec::new();
        for (code, [base, shifted]) in &self.keys {
            let shift = if keysyms.contains(base) {
                0
            } else if keysyms.contains(shifted) {
                SHIFT
            } else {
                continue;
            };
            for alt_bit in &alt {
                for meta_bit in &meta {
                    if alt_bit & meta_bit == 0 {
                        for lock in &self.lock_states {
                            combinations
                                .push((*code, primary_mods | shift | alt_bit | meta_bit | lock));
                        }
                    }
                }
            }
        }
        combinations.sort_unstable();
        combinations.dedup();
        combinations
    }
}

pub struct Listener {
    native: Native,
    group: usize,
    grabs: HashMap<(u8, u8), usize>,
    pressed: HashSet<u8>,
    pub ewmh: bool,
}

pub enum Input {
    Activation {
        index: usize,
        event: xproto::KeyPressEvent,
    },
    Other,
    Idle,
}

impl Listener {
    pub fn open() -> Result<Self> {
        let native = Native::connect()?;
        ensure!(native.supports_xkb()?, "The X display does not support XKB");
        let maps = xkb::MapPart::KEY_SYMS | xkb::MapPart::MODIFIER_MAP;
        native
            .connection
            .xkb_select_events(
                DEVICE,
                xkb::EventType::default(),
                xkb::EventType::MAP_NOTIFY | xkb::EventType::NEW_KEYBOARD_NOTIFY,
                maps,
                maps,
                &xkb::SelectEventsAux::default(),
            )?
            .check()?;
        let flag = xkb::PerClientFlag::DETECTABLE_AUTO_REPEAT;
        let empty = xkb::BoolCtrl::default();
        let _ = native
            .connection
            .xkb_per_client_flags(DEVICE, flag, flag, empty, empty, empty)?
            .reply();
        let ewmh = native.ewmh_supported().unwrap_or(false);
        Ok(Self {
            native,
            group: 0,
            grabs: HashMap::new(),
            pressed: HashSet::new(),
            ewmh,
        })
    }

    pub fn focused_app(&self) -> Result<Option<String>> {
        self.native.focused_app()
    }

    pub fn install(&mut self, registrations: &[Registration]) -> Result<usize> {
        let group = self.native.group()?;
        self.install_group(group, registrations)
    }

    fn install_group(&mut self, group: usize, registrations: &[Registration]) -> Result<usize> {
        let keymap = self.native.keymap(group)?;
        let mut planned = HashMap::new();
        let mut count = 0;
        for (index, registration) in registrations.iter().enumerate() {
            let keys = keymap.combinations(&registration.shortcut);
            if keys.is_empty() {
                eprintln!(
                    "{} has no mapping in the active XKB group",
                    registration.shortcut
                );
                continue;
            }
            for key in keys {
                if let Some(previous) = planned.insert(key, index) {
                    anyhow::bail!(
                        "{} and {} map to the same X11 combination in this layout",
                        registration.shortcut,
                        registrations[previous].shortcut
                    );
                }
            }
            count += 1;
        }
        for (code, mods) in self.grabs.keys() {
            self.native
                .connection
                .ungrab_key(*code, self.native.root, u16::from(*mods).into())?
                .check()?;
        }
        for ((code, mods), index) in &planned {
            let request = self.native.connection.grab_key(
                false,
                self.native.root,
                u16::from(*mods).into(),
                *code,
                xproto::GrabMode::ASYNC,
                xproto::GrabMode::SYNC,
            )?;
            request.check().with_context(|| {
                format!(
                    "X11 could not register {}. Another client may own it",
                    registrations[*index].shortcut
                )
            })?;
        }
        self.grabs = planned;
        self.group = group;
        Ok(count)
    }

    pub fn refresh_group(&mut self, registrations: &[Registration]) -> Result<()> {
        let group = self.native.group()?;
        if group != self.group {
            self.install_group(group, registrations)?;
        }
        Ok(())
    }

    pub fn poll(&mut self, registrations: &[Registration]) -> Result<Input> {
        let Some(event) = self.native.connection.poll_for_event()? else {
            return Ok(Input::Idle);
        };
        if event.raw_response_type() & 0x80 != 0 {
            return Ok(Input::Other);
        }
        match event {
            Event::KeyPress(event) => {
                let mods = u16::from(event.state) as u8;
                if let Some(index) = self.grabs.get(&(event.detail, mods)).copied()
                    && self.native.group()? == self.group
                {
                    if self.pressed.insert(event.detail) {
                        return Ok(Input::Activation { index, event });
                    }
                    self.allow(event.time, xproto::Allow::SYNC_KEYBOARD)?;
                } else {
                    self.pressed.clear();
                    self.allow(event.time, xproto::Allow::REPLAY_KEYBOARD)?;
                }
            }
            Event::KeyRelease(event) => {
                if self.pressed.remove(&event.detail) {
                    self.allow(event.time, xproto::Allow::SYNC_KEYBOARD)?;
                } else {
                    self.allow(event.time, xproto::Allow::REPLAY_KEYBOARD)?;
                }
            }
            Event::MappingNotify(event) if event.request != xproto::Mapping::POINTER => {
                self.install(registrations)?;
            }
            Event::XkbMapNotify(_) | Event::XkbNewKeyboardNotify(_) => {
                self.install(registrations)?;
            }
            _ => {}
        }
        Ok(Input::Other)
    }

    pub fn resolve(&mut self, event: xproto::KeyPressEvent, handled: bool) -> Result<()> {
        let mode = if handled {
            xproto::Allow::SYNC_KEYBOARD
        } else {
            self.pressed.remove(&event.detail);
            xproto::Allow::REPLAY_KEYBOARD
        };
        self.allow(event.time, mode)
    }

    fn allow(&self, time: xproto::Timestamp, mode: xproto::Allow) -> Result<()> {
        self.native.connection.allow_events(mode, time)?;
        self.native.connection.flush()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_characters_for_the_active_group_and_handles_lock_modifiers() {
        let key = xkb::KeySymMap {
            kt_index: [0; 4],
            group_info: 2,
            width: 2,
            syms: vec![49, 33, 43, 42],
        };
        assert_eq!(group_symbols(&key, 0), Some([49, 33]));
        assert_eq!(group_symbols(&key, 1), Some([43, 42]));
        assert_eq!(group_symbols(&key, 2), Some([49, 33]));
        let map = Keymap {
            keys: vec![(10, [49, 33])],
            lock_states: vec![0, 2, 16, 18],
            alt: 8,
            meta: 64,
        };
        assert_eq!(
            map.combinations(&Shortcut::parse("Ctrl+!").unwrap()),
            vec![(10, 5), (10, 7), (10, 21), (10, 23)]
        );
        assert_eq!(
            map.combinations(&Shortcut::parse("Ctrl+1").unwrap()),
            vec![(10, 4), (10, 6), (10, 20), (10, 22)]
        );
        assert!(
            map.combinations(&Shortcut::parse("Meta+R").unwrap())
                .is_empty()
        );
    }
}
