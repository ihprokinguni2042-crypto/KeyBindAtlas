use std::fs;
use std::io::{Read, Write};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;

use serde_json::{Value, json};
use tempfile::TempDir;

fn test_command(directory: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_keybindatlas"));
    command
        .env("KEYBINDATLAS_DATA_DIR", directory)
        .env("XDG_SESSION_TYPE", "tty")
        .env("XDG_CURRENT_DESKTOP", "Test")
        .env(
            "DBUS_SESSION_BUS_ADDRESS",
            "unix:path=/nonexistent/keybindatlas-test-bus",
        )
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env_remove("SWAYSOCK")
        .env_remove("I3SOCK")
        .env_remove("HYPRLAND_INSTANCE_SIGNATURE");
    command
}

fn response(result: Output) -> Value {
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout.split(|byte| *byte == b'\n').count(), 2);
    let result: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(result.is_object());
    result
}

fn call(directory: &Path, args: &[&str]) -> Value {
    response(test_command(directory).args(args).output().unwrap())
}

fn reject(directory: &Path, args: &[&str], fragment: &str) {
    let result = test_command(directory).args(args).output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    let error = String::from_utf8_lossy(&result.stderr);
    assert!(error.contains(fragment), "{error}");
}

#[test]
fn action_confirmation_checks_reviewed_payload_and_preserves_exact_arguments() {
    let directory = TempDir::new().unwrap();
    let path = directory.path();
    let marker = path.join("marker ; data");
    let args = marker.to_str().unwrap();
    let action = json!({"type":"sequence","steps":[
        {"type":"command","argv":["/usr/bin/touch", args]},
        {"type":"command","argv":["/usr/bin/printf", "child stdout must stay out of JSON"]}
    ]})
    .to_string();
    let bound = call(
        path,
        &[
            "bind",
            "Default",
            "Control+Alt+k",
            "--description",
            "Local check",
            "--action-json",
            &action,
        ],
    );
    let id = bound["id"].as_str().unwrap();
    assert_eq!(
        call(path, &["list"])["profiles"][0]["bindings"][0]["shortcut"],
        "Ctrl+Alt+K"
    );
    reject(path, &["run", "Default", id], "explicit --confirm");
    reject(
        path,
        &[
            "run",
            "Default",
            id,
            "--confirm",
            "--expected-action",
            r#"{"type":"command","argv":["/usr/bin/false"]}"#,
        ],
        "Action changed",
    );
    assert!(!marker.exists());
    call(
        path,
        &[
            "run",
            "Default",
            id,
            "--confirm",
            "--expected-action",
            &action,
        ],
    );
    assert!(marker.is_file());
    let replaced = call(
        path,
        &[
            "bind",
            "Default",
            "Ctrl+Plus",
            "--description",
            "Invalid executable check",
            "--exec",
            "/usr/bin/false",
            "--replace",
            id,
        ],
    );
    assert_eq!(replaced["id"], id);
    reject(path, &["run", "Default", id, "--confirm"], "Command failed");
    reject(path, &["unbind", "Default", id], "explicit --confirm");
    call(path, &["unbind", "Default", id, "--confirm"]);
    assert_eq!(call(path, &["list"])["profiles"][0]["bindings"], json!([]));
}

#[test]
fn profile_validation_checks_scope_and_concurrent_writes() {
    let directory = TempDir::new().unwrap();
    let path = directory.path();
    let mut children = Vec::new();
    for index in 0..8 {
        children.push(
            test_command(path)
                .args(["profile", "create", &format!("Profile {index}")])
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap(),
        );
    }
    for child in children {
        response(child.wait_with_output().unwrap());
    }
    assert_eq!(
        call(path, &["list"])["profiles"].as_array().unwrap().len(),
        9
    );
    call(
        path,
        &["profile", "focus", "Profile 0", "org.example.Editor"],
    );
    reject(
        path,
        &["profile", "focus", "Profile 1", "org.example.editor"],
        "only one focus profile",
    );
    reject(
        path,
        &["profile", "activate", "Profile 0"],
        "active fallback profile",
    );
    call(path, &["profile", "focus", "Profile 0", "--clear"]);
    call(path, &["profile", "activate", "Profile 0"]);
    let bind = |shortcut, application| {
        call(
            path,
            &[
                "bind",
                "Profile 0",
                shortcut,
                "--description",
                "Check",
                "--exec",
                "/usr/bin/true",
                "--app",
                application,
            ],
        );
    };
    bind("Alt+Ctrl+a", "App.One");
    bind("Ctrl+Alt+A", "App.Two");
    reject(
        path,
        &[
            "bind",
            "Profile 0",
            "CTRL+Alt+a",
            "--description",
            "Check",
            "--exec",
            "/usr/bin/true",
            "--app",
            "APP.ONE",
        ],
        "conflicts",
    );
    let statuses = call(path, &["status"]);
    assert_eq!(statuses["session"], "unknown");
    assert_eq!(statuses["global"], "unsupported");
    assert_eq!(statuses["application"], "unsupported");
    assert!(statuses["keyboard_layout"].is_null());
}

#[test]
fn import_export_and_backup_restore_validated_profiles_without_executing_actions() {
    let directory = TempDir::new().unwrap();
    let path = directory.path();
    let export = path.join("exports.json");
    call(path, &["export", export.to_str().unwrap()]);
    assert_eq!(
        fs::metadata(&export).unwrap().permissions().mode() & 0o777,
        0o600
    );
    reject(
        path,
        &["export", export.to_str().unwrap()],
        "new file at the destination",
    );
    call(path, &["export", export.to_str().unwrap(), "--overwrite"]);
    let unsafe_destination = path.join("link.json");
    symlink(&export, &unsafe_destination).unwrap();
    reject(
        path,
        &[
            "export",
            unsafe_destination.to_str().unwrap(),
            "--overwrite",
        ],
        "symbolic link",
    );
    reject(
        path,
        &["import", unsafe_destination.to_str().unwrap(), "--confirm"],
        "Could not open the import file",
    );
    let backup = call(path, &["backup"]);
    let backup = PathBuf::from(backup["path"].as_str().unwrap());
    assert!(backup.is_file());
    let marker = path.join("must-not-run");
    let original = json!({"active_profile":"Imported","profiles":[{"name":"Imported","bindings":[{
        "id":"legacy","shortcut":"Ctrl+Alt+k","description":"Legacy action","argv":["/usr/bin/touch",marker],"app":null
    }]}]});
    fs::write(&export, original.to_string()).unwrap();
    reject(
        path,
        &["import", export.to_str().unwrap()],
        "explicit --confirm",
    );
    let imported = call(path, &["import", export.to_str().unwrap(), "--confirm"]);
    assert!(Path::new(imported["backup"].as_str().unwrap()).is_file());
    let list = call(path, &["list"]);
    assert_eq!(list["active_profile"], "Imported");
    assert_eq!(
        list["profiles"][0]["bindings"][0]["action"]["type"],
        "command"
    );
    assert!(!marker.exists());
    let mut invalid = original;
    invalid["profiles"][0]["bindings"][0]["action"] =
        json!({"type":"command","argv":["/usr/bin/true"]});
    fs::write(&export, invalid.to_string()).unwrap();
    reject(
        path,
        &["import", export.to_str().unwrap(), "--confirm"],
        "argv must match",
    );
    assert_eq!(call(path, &["list"]), list);
    call(path, &["import", backup.to_str().unwrap(), "--confirm"]);
    assert_eq!(call(path, &["list"])["active_profile"], "Default");
}

#[test]
fn sway_ipc_reads_layout_and_known_conflicts_while_wayland_ignores_xwayland() {
    let directory = TempDir::new().unwrap();
    let path = directory.path();
    call(
        path,
        &[
            "bind",
            "Default",
            "Meta+K",
            "--description",
            "Test",
            "--exec",
            "/usr/bin/true",
        ],
    );
    let socket = path.join("sway.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let server = thread::spawn(move || {
        for _ in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            let mut header = [0; 14];
            stream.read_exact(&mut header).unwrap();
            assert_eq!(&header[..10], b"i3-ipc\0\0\0\0");
            let kind = u32::from_le_bytes(header[10..].try_into().unwrap());
            let reply = match kind {
                4 => json!({"nodes":[{"focused":true,"app_id":"org.example.Test","name":"Private title"}]}),
                9 => json!({"config":"set $mod Mod4\nbindsym $mod+k exec test"}),
                100 => json!([{"type":"keyboard","xkb_active_layout_name":"English (US)"}]),
                _ => panic!("unexpected request {kind}"),
            }.to_string();
            header[6..10].copy_from_slice(&(reply.len() as u32).to_le_bytes());
            stream.write_all(&header).unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });
    let result = test_command(path)
        .args(["status"])
        .env("XDG_SESSION_TYPE", "wayland")
        .env("XDG_CURRENT_DESKTOP", "Sway")
        .env("SWAYSOCK", &socket)
        .env("DISPLAY", ":991")
        .output()
        .unwrap();
    let status = response(result);
    server.join().unwrap();
    assert_eq!(status["session"], "wayland");
    assert_eq!(status["global"], "unavailable");
    assert_eq!(status["keyboard_layout"], "English (US)");
    assert_eq!(status["conflicts"][0]["source"], "Sway");
    assert!(!status.to_string().contains("Private title"));
}
