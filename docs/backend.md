# KeyBindAtlas backend

The Linux CLI stores shortcut profiles locally, reports desktop capabilities, and runs reviewed actions. It builds with Rust 1.89 or later.

Desktop-dependent features require the relevant session service, compositor socket, or X11 server. The GNOME adapter also uses `gsettings` when available. The D-Bus adapter uses zbus 6.9.0 or later. [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html)

```sh
cargo build --locked
./target/debug/keybindatlas list
./target/debug/keybindatlas status
```

## CLI contract

Normal commands emit one JSON object to stdout. Failures exit nonzero and explain the error on stderr. Subprocess output is discarded so an action cannot modify the JSON stream. The help and version commands print standard CLI text.

| Command | Purpose |
| --- | --- |
| `list` | Schema version, active fallback profile, profiles, and typed bindings |
| `status` | Session, desktop, keyboard layout where known, active capabilities, adapters, and known conflicts |
| `profile create NAME` | Create an empty profile |
| `profile activate NAME` | Select a profile without a focus rule as the fallback |
| `profile focus NAME APP` | Select this profile while the compositor reports the matching app identity |
| `profile focus NAME --clear` | Clear the focus rule |
| `profile delete NAME --confirm` | Remove a profile other than the fallback |
| `bind PROFILE SHORTCUT --description TEXT --exec /absolute/program [--arg=VALUE]…` | Save an executable and its literal argument vector as a command |
| `bind PROFILE SHORTCUT --description TEXT --action-json JSON` | Save a typed action |
| `bind … --app APP` | Restrict an assignment to one focused app |
| `bind … --replace ID` | Atomically edit the assignment without changing its ID |
| `unbind PROFILE ID --confirm` | Remove a saved binding |
| `run PROFILE ID --confirm [--expected-action JSON]` | Execute one explicitly reviewed action immediately |
| `listen --confirm` | Register the reviewed profile snapshot for the current session |
| `export FILE [--overwrite]` | Write a private JSON export. Overwriting needs an explicit flag. |
| `import FILE --confirm` | Validate the entire export, back up the current state, then install the profiles |
| `backup` | Write a private timestamped snapshot and return its path |

`list` returns `active_profile` and `profiles`. Each profile has `name`, `focus_app`, and `bindings`. Each binding has `id`, `shortcut`, `description`, `app`, `action`, and `argv`. The last field mirrors the argument vector for direct launch and command actions. Legacy profiles with `argv` and no `action` load as commands.

A shortcut is one chord in Qt PortableText notation, such as `Ctrl+Alt+K`, `Meta+Shift+PgUp`, or `Ctrl++`. Function keys may stand alone. Other keys require a modifier. Normalization catches duplicate chords within the same profile and app scope. App identities are compared case-insensitively using the compositor's app ID or the X11 window class. An app-specific assignment takes priority over a global one in the selected profile. A matching focus profile replaces the fallback profile while focused.

## Actions and consent

| Action JSON | Behavior |
| --- | --- |
| `{"type":"launch","argv":["/absolute/program","argument"]}` | Spawn a process without waiting for it to finish |
| `{"type":"command","argv":["/absolute/program","argument"]}` | Wait for the command to succeed, with a 30-second timeout |
| `{"type":"event","name":"Example event"}` | Deliver a desktop notification using the session's notification service |
| `{"type":"sequence","steps":[{"type":"command","argv":["/absolute/program"]}]}` | Run up to 12 launch, command, or event steps in order, stopping on failure |

Executables receive arguments directly and run with the caller's permissions. Review the action including its program and arguments before confirming. `run --expected-action` ties the confirmation to the reviewed JSON payload. `listen --confirm` uses the saved snapshot and stops on edits to the underlying profiles. Stop it with Ctrl+C or SIGTERM. Importing validates and saves actions for later review. Profile data does not start a listener automatically.

The data directory is `$XDG_DATA_HOME/keybindatlas`, falling back to `$HOME/.local/share/keybindatlas`. `KEYBINDATLAS_DATA_DIR` can point to another absolute directory. The CLI writes private files with an atomic replacement and serializes profile changes through a file lock. Restorable backups live in `backups/` within the data directory.

## Desktop support

| Integration | Behavior |
| --- | --- |
| Wayland | Registers through the XDG GlobalShortcuts portal when the desktop exposes it. The portal controls approval and may offer a different physical trigger. The CLI uses the IDs the portal approved. |
| X11 | Passively grabs the saved chords on the X display. XKB supplies the active layout and maps the chord to keycodes. A conflicting server registration reports an error. EWMH window managers can expose the active application's class for scoping. |
| KDE Plasma | Queries KGlobalAccel availability and KWin's keyboard layout service when reachable. On Wayland, global dispatch uses the portal. |
| GNOME | Reads configured input sources and standard shortcut schemas through GSettings. Configured sources do not identify the active layout when several sources are available. On Wayland, global dispatch depends on the installed portal. |
| Sway and i3 | Uses the documented compositor socket to read focused app identity and configured symbolic bindings. Sway also supplies active keyboard layouts. |
| Hyprland | Reads app identity, registered symbolic bindings, and keyboard layouts over the documented compositor socket. |

`global` uses `supported`, `approval_required`, `unsupported`, or `unavailable`. `application` and `focus_profiles` report whether desktop-wide dispatch can use focused application identity. GNOME and KDE Wayland sessions lack a general focus adapter in this release. With a Wayland portal and a supported focus adapter, the portal may consume a registered chord even while an unrelated app is focused. X11 replays a grabbed chord for which no action applies. An unsupported scope is skipped when registering.

Conflict reports include bindings seen in available desktop interfaces. Sway and i3 checks cover symbolic `bindsym` entries and simple variable aliases. Hyprland checks symbolic entries from active bind data. GNOME checks standard schemas. The running desktop ultimately grants or rejects registrations. Keycode-only compositor rules, multi-chord sequences, and unsupported modifier levels may be outside these checks. Wayland uses the portal even when an Xwayland display is present. The CLI never selects raw keyboard input devices, saves key events, or writes compositor configurations.

Protocol references [XDG GlobalShortcuts portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.GlobalShortcuts.html), [XDG Shortcuts specification](https://specifications.freedesktop.org/shortcuts-spec/latest/), [X11 GrabKey](https://www.x.org/releases/current/doc/libX11/libX11/libX11.html#XGrabKey), [Sway IPC](https://man.archlinux.org/man/sway-ipc.7.en), [i3 IPC](https://i3wm.org/docs/ipc.html), [Hyprland IPC](https://wiki.hypr.land/IPC/), and [KGlobalAccel D-Bus interface](https://invent.kde.org/frameworks/kglobalaccel/-/blob/master/src/org.kde.KGlobalAccel.xml).

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Tests cover shortcut normalization, XKB group and modifier mapping, focus routing, profile validation, concurrent updates, safe import and export, backup restoration, confirmation, live subprocess execution with literal arguments, and a fixture Sway socket. A private `dbus-daemon` test checks the portal exchange, consent denial, session filtering, action dispatch, and stopping after a profile edit. The suite uses temporary directories and isolated test services.
