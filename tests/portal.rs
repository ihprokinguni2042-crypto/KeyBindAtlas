use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value as Json;
use tempfile::TempDir;
use tokio::time::{sleep, timeout};
use zbus::message::Header;
use zbus::{Connection, OwnedObjectPath, OwnedVariant, Variant, connection::Builder, fdo};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";

type Properties = HashMap<String, OwnedVariant>;
type ShortcutList = Vec<(String, Properties)>;

struct PrivateBus {
    process: Child,
    address: String,
}

impl PrivateBus {
    fn start(directory: &Path) -> Option<Self> {
        let socket = directory.join("bus.sock");
        let mut process = match Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .arg(format!("--address=unix:path={}", socket.display()))
            .stdout(Stdio::piped())
            .spawn()
        {
            Ok(process) => process,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                eprintln!("Skipping portal integration test because dbus-daemon is unavailable");
                return None;
            }
            Err(error) => panic!("could not start a private session bus: {error}"),
        };
        let mut address = String::new();
        let reader = process.stdout.take().unwrap();
        BufReader::new(reader).read_line(&mut address).unwrap();
        let bus = Self {
            process,
            address: address.trim().to_owned(),
        };
        assert!(bus.address.starts_with("unix:path="));
        Some(bus)
    }

    fn cli(&self, directory: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_keybindatlas"));
        command
            .env("KEYBINDATLAS_DATA_DIR", directory)
            .env("DBUS_SESSION_BUS_ADDRESS", &self.address)
            .env("XDG_SESSION_TYPE", "wayland")
            .env("XDG_CURRENT_DESKTOP", "Test")
            .env_remove("DISPLAY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("SWAYSOCK")
            .env_remove("HYPRLAND_INSTANCE_SIGNATURE")
            .env_remove("I3SOCK");
        command
    }
}

impl Drop for PrivateBus {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

#[derive(Clone)]
struct Bound {
    session: OwnedObjectPath,
    id: String,
    recipient: String,
}

struct MockPortal {
    accept: Arc<AtomicBool>,
    available: Arc<AtomicBool>,
    bound: Arc<Mutex<Option<Bound>>>,
}

#[zbus::interface(name = "org.freedesktop.portal.GlobalShortcuts")]
impl MockPortal {
    #[zbus(property, name = "version")]
    fn version(&self) -> fdo::Result<u32> {
        if self.available.load(Ordering::Relaxed) {
            Ok(2)
        } else {
            Err(fdo::Error::UnknownProperty("version".into()))
        }
    }

    async fn create_session(
        &self,
        options: Properties,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<OwnedObjectPath> {
        let sender = header.sender().unwrap();
        let handle = handle_path("request", sender.as_str(), &options, "handle_token");
        let session = handle_path("session", sender.as_str(), &options, "session_handle_token");
        let data = HashMap::from([("session_handle", Variant::new(session.to_string()))]);
        connection
            .emit_signal(
                Some(sender.as_str()),
                handle.as_str(),
                REQUEST,
                "Response",
                &(0_u32, data),
            )
            .await
            .unwrap();
        Ok(handle)
    }

    async fn bind_shortcuts(
        &self,
        session: OwnedObjectPath,
        shortcuts: ShortcutList,
        parent_window: String,
        options: Properties,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<OwnedObjectPath> {
        assert!(parent_window.is_empty());
        let sender = header.sender().unwrap();
        let handle = handle_path("request", sender.as_str(), &options, "handle_token");
        assert_eq!(shortcuts.len(), 1);
        let (id, properties) = &shortcuts[0];
        assert_eq!(
            <&str>::try_from(&properties["preferred_trigger"]).unwrap(),
            "CTRL+ALT+K"
        );
        assert_eq!(
            <&str>::try_from(&properties["description"]).unwrap(),
            "Portal check"
        );
        let result = if self.accept.load(Ordering::Relaxed) {
            let response = vec![(
                id.clone(),
                HashMap::from([("trigger_description", Variant::new("Ctrl+Alt+K"))]),
            )];
            let data = HashMap::from([("shortcuts", Variant::new(response))]);
            connection
                .emit_signal(
                    Some(sender.as_str()),
                    handle.as_str(),
                    REQUEST,
                    "Response",
                    &(0_u32, data),
                )
                .await
        } else {
            connection
                .emit_signal(
                    Some(sender.as_str()),
                    handle.as_str(),
                    REQUEST,
                    "Response",
                    &(1_u32, Properties::new()),
                )
                .await
        };
        result.unwrap();
        *self.bound.lock().unwrap() = Some(Bound {
            session,
            id: id.clone(),
            recipient: sender.to_string(),
        });
        Ok(handle)
    }
}

fn handle_path(kind: &str, sender: &str, options: &Properties, token: &str) -> OwnedObjectPath {
    let sender = sender.trim_start_matches(':').replace('.', "_");
    let token = <&str>::try_from(&options[token]).unwrap();
    OwnedObjectPath::try_from(format!("{PATH}/{kind}/{sender}/{token}")).unwrap()
}

async fn wait_for<T>(mut condition: impl FnMut() -> Option<T>) -> T {
    timeout(Duration::from_secs(15), async {
        loop {
            if let Some(value) = condition() {
                return value;
            }
            sleep(Duration::from_millis(15)).await;
        }
    })
    .await
    .expect("condition timed out")
}

async fn activation(connection: &Connection, bound: &Bound, session: &OwnedObjectPath) {
    connection
        .emit_signal(
            Some(bound.recipient.as_str()),
            PATH,
            SHORTCUTS,
            "Activated",
            &(session, &bound.id, 2_u64, Properties::new()),
        )
        .await
        .unwrap();
}

#[tokio::test(flavor = "current_thread")]
async fn approved_wayland_portal_signals_dispatch_only_their_own_session_and_stop_on_edit() {
    let directory = TempDir::new().unwrap();
    let path = directory.path();
    let Some(bus) = PrivateBus::start(path) else {
        return;
    };
    let bound = Arc::new(Mutex::new(None));
    let accept = Arc::new(AtomicBool::new(true));
    let available = Arc::new(AtomicBool::new(true));
    let service = Builder::address(bus.address.as_str())
        .name(PORTAL)
        .serve_at(
            PATH,
            MockPortal {
                accept: accept.clone(),
                available: available.clone(),
                bound: bound.clone(),
            },
        )
        .build()
        .await
        .unwrap();
    let marker = path.join("marker");
    let bind = bus
        .cli(path)
        .args([
            "bind",
            "Default",
            "Ctrl+Alt+K",
            "--description",
            "Portal check",
            "--exec",
            "/usr/bin/touch",
            "--arg",
            marker.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        bind.status.success(),
        "{}",
        String::from_utf8_lossy(&bind.stderr)
    );
    // Keep the mock service polling its current-thread runtime while the CLI makes its D-Bus call.
    assert_eq!(global_support(&bus, path).await, "approval_required");
    let mut listener = bus
        .cli(path)
        .args(["listen", "--confirm"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let registration = wait_for(|| bound.lock().unwrap().clone()).await;
    let wrong_session =
        OwnedObjectPath::try_from("/org/freedesktop/portal/desktop/session/foreign/test").unwrap();
    activation(&service, &registration, &wrong_session).await;
    sleep(Duration::from_millis(80)).await;
    assert!(!marker.exists());
    activation(&service, &registration, &registration.session).await;
    wait_for(|| marker.exists().then_some(())).await;
    let edit = bus
        .cli(path)
        .args(["profile", "create", "Changed"])
        .output()
        .unwrap();
    assert!(edit.status.success());
    wait_for(|| listener.try_wait().unwrap()).await;
    let result = listener.wait_with_output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Profiles changed"));

    accept.store(false, Ordering::Relaxed);
    *bound.lock().unwrap() = None;
    let mut rejected = bus
        .cli(path)
        .args(["listen", "--confirm"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    wait_for(|| rejected.try_wait().unwrap()).await;
    let result = rejected.wait_with_output().unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("approval was canceled"));

    available.store(false, Ordering::Relaxed);
    assert_eq!(global_support(&bus, path).await, "unsupported");
}

async fn global_support(bus: &PrivateBus, path: &Path) -> String {
    let mut command = bus.cli(path);
    command.arg("status");
    let output = tokio::task::spawn_blocking(move || command.output())
        .await
        .unwrap()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status: Json = serde_json::from_slice(&output.stdout).unwrap();
    status["global"].as_str().unwrap().to_owned()
}
