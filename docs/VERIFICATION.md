# KeyBindAtlas 0.1.0 · Local verification

## Scope

Focused chord capture, keyboard preview, profile editing, conflict checks, private backups and JSON exchange are available. Actions include direct program launch, approved commands, notifications and sequences. The CLI can register a confirmed snapshot via the portal or X11. Desktop probes distinguish KDE, GNOME, Sway, i3 and Hyprland.

**Stack** — Rust, Tokio, zbus, X11, Qt Quick, C++17 and QML.

[Source tree](../) · [Build prerequisites](../README.md) · [Tests](../tests/)

## Build and launch

From this repository root on Linux, with the prerequisites installed:

```sh
cargo build --locked
cmake -S . -B build -DBUILD_TESTING=ON
cmake --build build --parallel 2
./build/KeyBindAtlas
```

## Verification

Both desktop CTest targets passed. The Qt suite reported seven passes and no skips, including a real CLI round trip in a temporary profile. See the Actions run for the complete Rust and portal suite on this revision.

Coverage includes profile, validation, action and conflict tests, an isolated portal session and Qt editor tests. See the desktop matrix for live session constraints.

## Known limits

The graphical editor uses window-scoped capture. Global registration is a separate CLI listener. Global shortcuts and application focus depend on the desktop. Arbitrary system configurations are not rewritten or backed up. Real grants and key activation were not tested across all compositors.

## Next work

- [ ] Validate live portal grants, editing, revocation, restart and layout switching across supported desktop versions.
- [ ] Add richer per-desktop conflict diagnostics, system configuration backup adapters and a graphical global listener lifecycle.
- [ ] Extend event triggers and multi-chord shortcuts while keeping capture explicitly scoped.

## Publication status

Local source preview under [GPL-3.0-only](../LICENSE). The source tree includes
[dependency notices](THIRD_PARTY.md), contribution guidance and a CI workflow.
This record describes local testing. Check the Actions tab for hosted CI and
current dependency audit results. Version 0.1.0 is a development preview.
