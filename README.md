# KeyBindAtlas

**0.1.0 · GPL-3.0-only · local development preview**

Manage keyboard shortcuts as local profiles. Record a combination in the focused editor, review collisions, pick a program and inspect its arguments before testing. Check the session's capabilities before using a global binding.

## Build and run on Linux

Use a current stable Rust toolchain, CMake 3.21+, a C++17 compiler, Ninja, Qt 6.8+ development files with Quick, Controls, Dialogs, Widgets and Test, plus a D-Bus session and an appropriate desktop portal for portal shortcuts. Run from this repository's root.

```sh
cargo build --locked
cmake -S . -B build -DBUILD_TESTING=ON
cmake --build build --parallel 2
./build/KeyBindAtlas
```

The desktop launches this project's Rust executable directly. Keep both components in the layout above or install them side by side.

## Try a profile safely

```sh
./target/debug/keybindatlas status
./target/debug/keybindatlas list
```

Build a profile with a harmless application first. Test the combination inside the window before registering global shortcuts. Imported profiles may refer to arbitrary programs. Inspect every command and argument before approval. Arguments and profile backups should contain no credentials.

Desktop policies differ. A Wayland compositor controls global grants and may not expose the focused application. In that case use a supported scope or select a profile manually. The recorder does not keep a general keyboard history.

[Engine, sessions and commands](docs/backend.md) · [Editor and testing](docs/desktop.md)

## Verify

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software ctest --test-dir build --output-on-failure
```

See [CI](.github/workflows/ci.yml) for the clean build and dependency checks.

## Project information

[Roadmap](ROADMAP.md) · [Changes](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Community](CODE_OF_CONDUCT.md)

SPDX-License-Identifier: GPL-3.0-only

The project is distributed under the [full GPL-3.0-only license](LICENSE). See [third-party notices](docs/THIRD_PARTY.md) for dependency terms.
