use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use futures_util::{StreamExt, stream};
use serde::Serialize;
use serde_json::Value;
use tokio::process::Command;
use tokio::time::timeout;
use zbus::Connection;

use crate::portal;
use crate::shortcut::Shortcut;
use crate::store::Store;
use crate::x11;

const SOCKET_TIMEOUT: Duration = Duration::from_millis(300);
const DBUS_TIMEOUT: Duration = Duration::from_secs(2);
const IPC_LIMIT: usize = 8 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Session {
    Wayland,
    X11,
    Unknown,
}

impl Session {
    pub fn detect() -> Self {
        let declared = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
        let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty());
        let x11 = std::env::var_os("DISPLAY").is_some_and(|name| !name.is_empty());
        match declared.as_str() {
            "wayland" => Self::Wayland,
            "x11" if !wayland => Self::X11,
            _ if wayland => Self::Wayland,
            _ if x11 && declared.is_empty() => Self::X11,
            _ => Self::Unknown,
        }
    }
}

pub async fn bus() -> Result<Connection> {
    let builder = zbus::connection::Builder::session()?.method_timeout(DBUS_TIMEOUT);
    Ok(timeout(DBUS_TIMEOUT, builder.build())
        .await
        .context("Session bus connection timed out")??)
}

#[derive(Clone, Debug)]
pub enum Compositor {
    Sway(PathBuf),
    I3(PathBuf),
    Hyprland(PathBuf),
}

impl Compositor {
    pub fn detect(session: Session) -> Option<Self> {
        let absolute_path = |name| {
            std::env::var_os(name)
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
        };
        match session {
            Session::Wayland => {
                if let Some(path) = absolute_path("SWAYSOCK") {
                    return Some(Self::Sway(path));
                }
                let signature = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
                if signature.is_empty()
                    || !signature
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
                {
                    return None;
                }
                let socket = absolute_path("XDG_RUNTIME_DIR")?
                    .join("hypr")
                    .join(signature)
                    .join(".socket.sock");
                Some(Self::Hyprland(socket))
            }
            Session::X11 => absolute_path("I3SOCK")
                .or_else(x11::i3_socket)
                .map(Self::I3),
            Session::Unknown => None,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Sway(_) => "Sway",
            Self::I3(_) => "i3",
            Self::Hyprland(_) => "Hyprland",
        }
    }

    pub fn focused_app(&self) -> Result<Option<String>> {
        match self {
            Self::Sway(path) | Self::I3(path) => Ok(tree_identity(&i3_request(path, 4)?)),
            Self::Hyprland(path) => Ok(hypr_identity(&hypr_request(path, "j/activewindow")?)),
        }
    }

    fn layout(&self) -> Result<Option<String>> {
        match self {
            Self::Sway(path) => Ok(keyboard_layout(
                &i3_request(path, 100)?,
                "xkb_active_layout_name",
            )),
            Self::I3(_) => Ok(None),
            Self::Hyprland(path) => Ok(keyboard_layout(
                &hypr_request(path, "j/devices")?["keyboards"],
                "active_keymap",
            )),
        }
    }

    fn configured_shortcuts(&self) -> Result<HashSet<Shortcut>> {
        match self {
            Self::Sway(path) | Self::I3(path) => {
                let response = i3_request(path, 9)?;
                Ok(i3_shortcuts(
                    response["config"]
                        .as_str()
                        .context("Missing compositor configuration")?,
                ))
            }
            Self::Hyprland(path) => Ok(hypr_shortcuts(&hypr_request(path, "j/binds")?)),
        }
    }
}

fn connect(path: &Path) -> Result<UnixStream> {
    let socket = UnixStream::connect(path).context("Compositor IPC socket is unavailable")?;
    socket.set_read_timeout(Some(SOCKET_TIMEOUT))?;
    socket.set_write_timeout(Some(SOCKET_TIMEOUT))?;
    Ok(socket)
}

fn i3_request(path: &Path, kind: u32) -> Result<Value> {
    let mut socket = connect(path)?;
    let mut header = [0; 14];
    header[..6].copy_from_slice(b"i3-ipc");
    header[10..].copy_from_slice(&kind.to_le_bytes());
    socket.write_all(&header)?;
    socket.read_exact(&mut header)?;
    ensure!(&header[..6] == b"i3-ipc", "Invalid compositor IPC header");
    ensure!(
        u32::from_le_bytes(header[10..].try_into()?) == kind,
        "Unexpected compositor reply type"
    );
    let length = u32::from_le_bytes(header[6..10].try_into()?) as usize;
    ensure!(length <= IPC_LIMIT, "Compositor reply exceeds 8 MiB");
    let mut data = vec![0; length];
    socket.read_exact(&mut data)?;
    Ok(serde_json::from_slice(&data)?)
}

fn hypr_request(path: &Path, command: &str) -> Result<Value> {
    let mut socket = connect(path)?;
    socket.write_all(command.as_bytes())?;
    let mut data = Vec::new();
    socket.take(IPC_LIMIT as u64 + 1).read_to_end(&mut data)?;
    ensure!(data.len() <= IPC_LIMIT, "Compositor reply exceeds 8 MiB");
    Ok(serde_json::from_slice(&data)?)
}

fn tree_identity(node: &Value) -> Option<String> {
    if node["focused"].as_bool() == Some(true) {
        [
            node["app_id"].as_str(),
            node["window_properties"]["class"].as_str(),
            node["window_properties"]["instance"].as_str(),
        ]
        .into_iter()
        .flatten()
        .find(|identity| !identity.is_empty())
        .map(str::to_owned)
    } else {
        [&node["nodes"], &node["floating_nodes"]]
            .into_iter()
            .filter_map(Value::as_array)
            .flatten()
            .find_map(tree_identity)
    }
}

fn hypr_identity(window: &Value) -> Option<String> {
    [window["class"].as_str(), window["initialClass"].as_str()]
        .into_iter()
        .flatten()
        .find(|identity| !identity.is_empty())
        .map(str::to_owned)
}

fn keyboard_layout(devices: &Value, key: &str) -> Option<String> {
    let layouts: BTreeSet<_> = devices
        .as_array()?
        .iter()
        .filter_map(|device| device[key].as_str())
        .filter(|layout| !layout.is_empty())
        .collect();
    (!layouts.is_empty()).then(|| layouts.into_iter().collect::<Vec<_>>().join(" / "))
}

fn i3_shortcuts(config: &str) -> HashSet<Shortcut> {
    let mut variables = HashMap::<&str, &str>::new();
    let mut shortcuts = HashSet::new();
    for line in config.lines() {
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("set") => {
                if let (Some(name), Some(value)) = (fields.next(), fields.next())
                    && name.starts_with('$')
                {
                    variables.insert(name, value);
                }
            }
            Some("bindsym") => {
                if let Some(chord) = fields.find(|value| !value.starts_with("--")) {
                    let mut chord = chord.to_owned();
                    for _ in 0..5 {
                        let previous = chord.clone();
                        chord = chord
                            .split('+')
                            .map(|part| variables.get(part).copied().unwrap_or(part))
                            .collect::<Vec<_>>()
                            .join("+");
                        if chord == previous {
                            break;
                        }
                    }
                    if let Ok(shortcut) = Shortcut::parse(&chord) {
                        shortcuts.insert(shortcut);
                    }
                }
            }
            _ => {}
        }
    }
    shortcuts
}

fn hypr_shortcuts(binds: &Value) -> HashSet<Shortcut> {
    binds
        .as_array()
        .into_iter()
        .flatten()
        .filter(|binding| binding["mouse"].as_bool() != Some(true))
        .filter_map(|binding| {
            let mods = u8::try_from(binding["modmask"].as_u64()?).ok()?;
            Shortcut::from_parts(mods, binding["key"].as_str()?).ok()
        })
        .collect()
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Support {
    Supported,
    ApprovalRequired,
    Unsupported,
    Unavailable,
}

#[derive(Serialize)]
struct Adapter {
    name: &'static str,
    support: Support,
    detail: &'static str,
}

#[derive(Serialize)]
struct Conflict<'a> {
    profile: &'a str,
    binding: &'a str,
    shortcut: &'a str,
    source: &'static str,
}

#[derive(Serialize)]
pub struct Status<'a> {
    session: Session,
    desktop: String,
    keyboard_layout: Option<String>,
    configured_input_sources: Vec<String>,
    global: Support,
    application: Support,
    focus_profiles: Support,
    adapters: Vec<Adapter>,
    conflicts: Vec<Conflict<'a>>,
}

struct DesktopData {
    adapter: Adapter,
    layout: Option<String>,
    configured_input_sources: Vec<String>,
    shortcuts: HashSet<Shortcut>,
}

fn probe_compositor(compositor: Compositor) -> (DesktopData, bool) {
    let focus = compositor.focused_app().is_ok();
    let layout = compositor.layout().ok().flatten();
    let shortcuts = compositor.configured_shortcuts();
    let adapter = Adapter {
        name: compositor.name(),
        support: if focus || layout.is_some() || shortcuts.is_ok() {
            Support::Supported
        } else {
            Support::Unavailable
        },
        detail: "Read-only compositor IPC for focused application identity and configured symbol bindings",
    };
    (
        DesktopData {
            adapter,
            layout,
            configured_input_sources: vec![],
            shortcuts: shortcuts.unwrap_or_default(),
        },
        focus,
    )
}

async fn gsettings(args: &[&str]) -> Option<String> {
    let output = timeout(
        DBUS_TIMEOUT,
        Command::new("gsettings")
            .args(args)
            .env("LC_ALL", "C")
            .kill_on_drop(true)
            .output(),
    )
    .await
    .ok()?
    .ok()?;
    if output.status.success() && output.stdout.len() <= 256 * 1024 {
        String::from_utf8(output.stdout).ok()
    } else {
        None
    }
}

fn quoted_values(text: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut value = String::new();
    let mut quote = None;
    let mut escaped = false;
    for ch in text.chars() {
        if let Some(delimiter) = quote {
            if escaped {
                value.push(ch);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == delimiter {
                values.push(std::mem::take(&mut value));
                quote = None;
            } else {
                value.push(ch);
            }
        } else if matches!(ch, '\'' | '"') {
            quote = Some(ch);
        }
    }
    values
}

async fn gnome() -> DesktopData {
    let (sources, shell_keys, media_keys, mutter_keys) = tokio::join!(
        gsettings(&["get", "org.gnome.desktop.input-sources", "sources"]),
        gsettings(&["list-recursively", "org.gnome.desktop.wm.keybindings"]),
        gsettings(&[
            "list-recursively",
            "org.gnome.settings-daemon.plugins.media-keys"
        ]),
        gsettings(&["list-recursively", "org.gnome.mutter.keybindings"]),
    );
    let readable =
        sources.is_some() || shell_keys.is_some() || media_keys.is_some() || mutter_keys.is_some();
    let configured_input_sources = sources
        .as_deref()
        .map(quoted_values)
        .unwrap_or_default()
        .chunks_exact(2)
        .map(|pair| format!("{}:{}", pair[0], pair[1]))
        .collect::<Vec<_>>();
    let layout = (configured_input_sources.len() == 1).then(|| configured_input_sources[0].clone());
    let shortcuts = [shell_keys, media_keys, mutter_keys]
        .into_iter()
        .flatten()
        .flat_map(|text| quoted_values(&text))
        .filter_map(|value| Shortcut::from_gtk(&value))
        .collect();
    DesktopData {
        adapter: Adapter {
            name: "GNOME",
            support: if readable {
                Support::Supported
            } else {
                Support::Unavailable
            },
            detail: "Reads configured GSettings bindings and input sources. Multiple sources do not reveal the active layout.",
        },
        layout,
        configured_input_sources,
        shortcuts,
    }
}

async fn kde_layout(connection: &Connection) -> Option<String> {
    let proxy = zbus::Proxy::new(
        connection,
        "org.kde.keyboard",
        "/Layouts",
        "org.kde.KeyboardLayouts",
    )
    .await
    .ok()?;
    let (index, layouts): (
        zbus::Result<u32>,
        zbus::Result<Vec<(String, String, String)>>,
    ) = tokio::join!(
        proxy.call("getLayout", &()),
        proxy.call("getLayoutsList", &())
    );
    let layout = layouts.ok()?.into_iter().nth(index.ok()? as usize)?;
    [layout.2, layout.1, layout.0]
        .into_iter()
        .find(|name| !name.is_empty())
}

async fn kde_conflicts(
    connection: &Connection,
    keys: &BTreeSet<Shortcut>,
) -> Option<HashSet<Shortcut>> {
    let proxy = zbus::Proxy::new(
        connection,
        "org.kde.kglobalaccel",
        "/kglobalaccel",
        "org.kde.KGlobalAccel",
    )
    .await
    .ok()?;
    let _: Vec<zbus::zvariant::OwnedObjectPath> = proxy.call("allComponents", &()).await.ok()?;
    let mut queries = stream::iter(keys)
        .map(|key| {
            let proxy = &proxy;
            async move {
                let available: zbus::Result<bool> = proxy
                    .call(
                        "isGlobalShortcutAvailable",
                        &(key.qt_combination(), "org.keybindatlas.KeyBindAtlas"),
                    )
                    .await;
                matches!(available, Ok(false)).then(|| key.clone())
            }
        })
        .buffer_unordered(8);
    let mut conflicts = HashSet::new();
    let _ = timeout(DBUS_TIMEOUT, async {
        while let Some(result) = queries.next().await {
            if let Some(conflict) = result {
                conflicts.insert(conflict);
            }
        }
    })
    .await;
    Some(conflicts)
}

async fn kde(keys: &BTreeSet<Shortcut>) -> DesktopData {
    let (layout, shortcuts) = if let Ok(connection) = bus().await {
        tokio::join!(kde_layout(&connection), kde_conflicts(&connection, keys))
    } else {
        (None, None)
    };
    let reachable = shortcuts.is_some() || layout.is_some();
    DesktopData {
        adapter: Adapter {
            name: "KDE Plasma",
            support: if reachable {
                Support::Supported
            } else {
                Support::Unavailable
            },
            detail: "Read-only KGlobalAccel availability checks and KWin keyboard layout information",
        },
        layout,
        configured_input_sources: vec![],
        shortcuts: shortcuts.unwrap_or_default(),
    }
}

pub async fn status(store: &Store) -> Status<'_> {
    let session = Session::detect();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .filter(|name| !name.is_empty())
        .or_else(|| std::env::var("DESKTOP_SESSION").ok())
        .unwrap_or_else(|| "Unknown".into());
    let desktop_lower = desktop.to_ascii_lowercase();
    let keys = store
        .profiles
        .iter()
        .flat_map(|profile| &profile.bindings)
        .filter_map(|binding| Shortcut::parse(&binding.shortcut).ok())
        .collect::<BTreeSet<_>>();
    let compositor = Compositor::detect(session);
    let compositor_expected = compositor.is_some();
    let (compositor, x11, environment, portal) = tokio::join!(
        async {
            match compositor {
                Some(compositor) => {
                    tokio::task::spawn_blocking(move || probe_compositor(compositor))
                        .await
                        .ok()
                }
                None => None,
            }
        },
        async {
            if session == Session::X11 {
                tokio::task::spawn_blocking(x11::probe).await.ok()
            } else {
                None
            }
        },
        async {
            if desktop_lower
                .split(':')
                .any(|name| name == "kde" || name == "plasma")
            {
                Some(kde(&keys).await)
            } else if desktop_lower.split(':').any(|name| name == "gnome") {
                Some(gnome().await)
            } else {
                None
            }
        },
        async {
            if session == Session::Wayland {
                Some(portal::availability().await)
            } else {
                None
            }
        },
    );
    let mut status = Status {
        session,
        desktop,
        keyboard_layout: None,
        configured_input_sources: vec![],
        global: Support::Unsupported,
        application: Support::Unsupported,
        focus_profiles: Support::Unsupported,
        adapters: vec![],
        conflicts: vec![],
    };
    let mut focus = false;
    if let Some((compositor, can_focus)) = compositor {
        focus |= can_focus;
        status.add_data(compositor, store);
    }
    if let Some((connected, layout, can_focus)) = x11 {
        focus |= can_focus;
        status.keyboard_layout = status.keyboard_layout.or(layout);
        status.global = if connected {
            Support::Supported
        } else {
            Support::Unavailable
        };
        status.adapters.push(Adapter {
            name: "X11 passive grabs",
            support: status.global,
            detail: "Registers exact bindings with XKB. The X server can reject combinations already owned by another client.",
        });
    }
    if let Some(environment) = environment {
        status.add_data(environment, store);
    }
    if let Some((support, detail)) = portal {
        status.global = support;
        status.adapters.push(Adapter {
            name: "XDG GlobalShortcuts portal",
            support,
            detail,
        });
    }
    if focus {
        status.application = match status.global {
            Support::Supported | Support::ApprovalRequired => Support::Supported,
            support => support,
        };
        status.focus_profiles = status.application;
    } else if compositor_expected
        || (session == Session::X11 && matches!(status.global, Support::Unavailable))
    {
        status.application = Support::Unavailable;
        status.focus_profiles = Support::Unavailable;
    }
    status
}

impl<'a> Status<'a> {
    fn add_data(&mut self, data: DesktopData, store: &'a Store) {
        if self.keyboard_layout.is_none() {
            self.keyboard_layout = data.layout;
        }
        self.configured_input_sources
            .extend(data.configured_input_sources);
        for profile in &store.profiles {
            for binding in &profile.bindings {
                if Shortcut::parse(&binding.shortcut).is_ok_and(|key| data.shortcuts.contains(&key))
                {
                    self.conflicts.push(Conflict {
                        profile: &profile.name,
                        binding: &binding.id,
                        shortcut: &binding.shortcut,
                        source: data.adapter.name,
                    });
                }
            }
        }
        self.adapters.push(data.adapter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn desktop_data_is_normalized_and_focus_uses_only_application_identity() {
        let keys = i3_shortcuts(
            "set $mod Mod4\n# bindsym Ctrl+x ignore\nbindsym --release $mod+Shift+Return exec env x\nbindcode $mod+24 ignore",
        );
        assert_eq!(
            keys,
            HashSet::from([Shortcut::parse("Shift+Meta+Return").unwrap()])
        );
        let tree = json!({"nodes":[{"floating_nodes":[{"focused":true,"name":"Private title","window_properties":{"class":"TestApp"}}]}]});
        assert_eq!(tree_identity(&tree).as_deref(), Some("TestApp"));
        assert_eq!(
            hypr_identity(&json!({"class":"app","title":"Private title"})).as_deref(),
            Some("app")
        );
        let bindings = hypr_shortcuts(
            &json!([{"modmask":68,"key":"K"},{"modmask":68,"key":"L","mouse":true}]),
        );
        assert_eq!(
            bindings,
            HashSet::from([Shortcut::parse("Ctrl+Meta+K").unwrap()])
        );
        assert_eq!(
            quoted_values("[('xkb', 'us'), ('ibus', 'mozc') ]"),
            ["xkb", "us", "ibus", "mozc"]
        );
    }
}
