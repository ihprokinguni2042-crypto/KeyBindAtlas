# Desktop application

KeyBindAtlas uses Qt Quick Controls and a C++ bridge to the Rust CLI. Linux builds require CMake 3.21+, a C++17 compiler, and Qt 6.5+ with Gui, Qml, Quick, QuickControls2, and QuickDialogs2. Qt Test is required when CTest is enabled.

```sh
cargo build --locked
cmake -S . -B build
cmake --build build
./build/KeyBindAtlas
```

The desktop application looks for `keybindatlas` beside itself, under `target/release` or `target/debug` in the parent project directory, and on `PATH`. Set `KEYBINDATLAS_CLI` to an absolute executable path to select a binary explicitly, including for out-of-tree builds. The CLI manages the configuration on disk.

## Bindings and profiles

- Record one combination with **Record shortcut**. Use a function key or a modifier with another key. Escape, loss of focus, or closing the editor ends capture. The test bench uses the same capture control. The keyboard preview highlights the keys of the selected or recorded shortcut.
- Create and edit bindings with an application executable, an approved command, a desktop notification, or an ordered sequence. Executable paths are absolute. Each argument has a separate field and passes to the CLI as a literal value.
- Use search and the action type filter to narrow the active profile's binding list. Profiles can be created, switched, deleted when inactive, or assigned an application focus rule for a compatible adapter. A profile with a focus rule is selected by its adapter. Clear the rule to activate that profile manually.
- To activate a window shortcut, open **Bindings** and give the application window focus. Only bindings in the active profile with an empty application scope are registered there. Search, dialogs, and other pages suspend that path.
- Review the full executable arguments or event data before confirming a run. The CLI compares the reviewed action against the saved action before executing it. Capturing a key in the editor or test bench only updates the capture result.
- **Test bench** resolves a captured shortcut against the active profile and displays conflicts reported by the CLI. A separate **Run action** control opens the confirmation dialog.

## Configuration and session support

**Settings** includes Light and Dark appearances. Light is the default, and the theme preference is saved locally. The configuration panel imports, exports, and backs up CLI profiles. Import preserves a backup of the current configuration before replacing it. An export to an existing path needs separate overwrite approval. A backup's path is shown after the CLI creates it.

The capabilities panel reports the CLI's current session, desktop, and adapters. Desktop-wide shortcuts and automatic foreground rules depend on CLI adapter availability and desktop permissions. Start the available global adapter with `keybindatlas listen --confirm` from a supported desktop session. The Qt application captures and registers shortcuts within its own window. Refer to [backend setup](backend.md) for supported adapters and their activation steps.

## Verification

```sh
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software ./build/KeyBindAtlas --smoke-test
ctest --test-dir build --output-on-failure
```

The smoke test loads the application QML without starting the CLI. The desktop test suite checks portable key formatting, literal process arguments, diagnostic and timeout handling, explicit capture, shortcut activation in the focused window, and the confirmation payload. With a built CLI available, it also round-trips bindings, execution approval, export, backup, and import in a temporary configuration directory.
