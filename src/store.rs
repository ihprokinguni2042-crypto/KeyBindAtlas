use std::collections::HashSet;
use std::fs::{self, DirBuilder, File, Metadata, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;
use uuid::Uuid;

use crate::action::Action;
use crate::shortcut::Shortcut;

const LIMIT: usize = 2 * 1024 * 1024;
const VERSION: u32 = 1;
const DATA_FILE: &str = "profiles.json";
const LOCK_FILE: &str = "profiles.lock";
const LISTENER_LOCK: &str = "listener.lock";
const BACKUPS: &str = "backups";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "RawBinding")]
pub struct Binding {
    pub id: String,
    pub shortcut: String,
    pub description: String,
    pub app: Option<String>,
    argv: Vec<String>,
    pub action: Action,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBinding {
    id: String,
    shortcut: String,
    description: String,
    #[serde(default)]
    app: Option<String>,
    #[serde(default)]
    argv: Vec<String>,
    #[serde(default)]
    action: Option<Action>,
}

impl TryFrom<RawBinding> for Binding {
    type Error = &'static str;

    fn try_from(raw: RawBinding) -> std::result::Result<Self, Self::Error> {
        let action = match raw.action {
            Some(action) => {
                if !raw.argv.is_empty() && raw.argv != action.argv() {
                    return Err("argv must match the typed action");
                }
                action
            }
            None => Action::Command { argv: raw.argv },
        };
        Ok(Self::new(
            raw.id,
            raw.shortcut,
            raw.description,
            raw.app,
            action,
        ))
    }
}

impl Binding {
    pub fn new(
        id: String,
        shortcut: String,
        description: String,
        app: Option<String>,
        action: Action,
    ) -> Self {
        Self {
            id,
            shortcut,
            description,
            app,
            argv: action.argv().to_vec(),
            action,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    #[serde(default)]
    pub focus_app: Option<String>,
    pub bindings: Vec<Binding>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    #[serde(default = "schema_version")]
    pub schema_version: u32,
    pub active_profile: String,
    pub profiles: Vec<Profile>,
}

fn schema_version() -> u32 {
    VERSION
}

impl Default for Store {
    fn default() -> Self {
        Self {
            schema_version: VERSION,
            active_profile: "Default".into(),
            profiles: vec![Profile {
                name: "Default".into(),
                focus_app: None,
                bindings: vec![],
            }],
        }
    }
}

impl Store {
    pub fn profile(&self, name: &str) -> Result<&Profile> {
        self.profiles
            .iter()
            .find(|profile| profile.name == name)
            .context("Profile does not exist")
    }

    pub fn profile_mut(&mut self, name: &str) -> Result<&mut Profile> {
        self.profiles
            .iter_mut()
            .find(|profile| profile.name == name)
            .context("Profile does not exist")
    }

    pub fn binding(&self, profile: &str, id: &str) -> Result<&Binding> {
        self.profile(profile)?
            .bindings
            .iter()
            .find(|binding| binding.id == id)
            .context("Binding does not exist in this profile")
    }

    pub fn validate(&mut self) -> Result<()> {
        ensure!(
            self.schema_version == VERSION,
            "Unsupported profile file version"
        );
        ensure!(
            (1..=64).contains(&self.profiles.len()),
            "Expected 1 to 64 profiles"
        );
        ensure!(
            self.profiles
                .iter()
                .map(|p| p.bindings.len())
                .sum::<usize>()
                <= 512,
            "Profiles support at most 512 bindings in total"
        );
        ensure!(
            self.profile(&self.active_profile)?.focus_app.is_none(),
            "The active fallback profile cannot have an application focus rule"
        );
        let mut profiles = HashSet::new();
        let mut apps = HashSet::new();
        let mut ids = HashSet::new();
        for profile in &mut self.profiles {
            validate_text(&profile.name, 80, "profile name")?;
            ensure!(
                profiles.insert(profile.name.as_str()),
                "Profile names must be unique"
            );
            if let Some(app) = &profile.focus_app {
                validate_text(app, 160, "application identity")?;
                ensure!(
                    apps.insert(app.to_ascii_lowercase()),
                    "An application can select only one focus profile"
                );
            }
            let mut shortcuts = HashSet::new();
            for binding in &mut profile.bindings {
                ensure!(
                    !binding.id.is_empty()
                        && binding.id.len() <= 100
                        && binding
                            .id
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte)),
                    "Invalid binding ID"
                );
                ensure!(
                    ids.insert(binding.id.as_str()),
                    "Binding IDs must be unique"
                );
                validate_text(&binding.description, 240, "binding description")?;
                if let Some(app) = &binding.app {
                    validate_text(app, 160, "application identity")?;
                    ensure!(
                        profile
                            .focus_app
                            .as_ref()
                            .is_none_or(|focus| focus.eq_ignore_ascii_case(app)),
                        "An app-scoped binding must match its profile's focus application"
                    );
                }
                binding.action.validate()?;
                let shortcut = Shortcut::parse(&binding.shortcut)?;
                binding.shortcut = shortcut.to_string();
                let app = binding.app.as_ref().map(|name| name.to_ascii_lowercase());
                ensure!(
                    shortcuts.insert((shortcut, app)),
                    "Shortcut {} conflicts with an existing binding in the same scope",
                    binding.shortcut
                );
            }
        }
        Ok(())
    }
}

fn validate_text(text: &str, max: usize, label: &str) -> Result<()> {
    ensure!(
        !text.is_empty()
            && text.trim() == text
            && text.len() <= max
            && !text.chars().any(char::is_control),
        "Invalid {label}. Enter 1 to {max} printable bytes without surrounding whitespace"
    );
    Ok(())
}

pub struct Repository {
    directory: PathBuf,
}

impl Repository {
    pub fn from_env() -> Result<Self> {
        let directory = if let Some(value) = std::env::var_os("KEYBINDATLAS_DATA_DIR") {
            let path = PathBuf::from(value);
            ensure!(
                path.is_absolute(),
                "KEYBINDATLAS_DATA_DIR must be an absolute path"
            );
            path
        } else if let Some(path) = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
        {
            path.join("keybindatlas")
        } else {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .context("Set HOME or KEYBINDATLAS_DATA_DIR")?;
            home.join(".local/share/keybindatlas")
        };
        Ok(Self { directory })
    }

    pub fn load(&self) -> Result<Store> {
        if !self.exists()? {
            return Ok(Store::default());
        }
        let path = self.directory.join(DATA_FILE);
        match open_regular(&path) {
            Ok(file) => {
                ensure_private_owner(&file.metadata()?)?;
                deserialize(file).context("Invalid saved profiles")
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Store::default()),
            Err(error) => Err(error).context("Could not open saved profiles"),
        }
    }

    pub fn update(&self, change: impl FnOnce(&mut Store) -> Result<()>) -> Result<Store> {
        let _lock = self.lock(LOCK_FILE)?;
        let mut store = self.load()?;
        change(&mut store)?;
        store.validate()?;
        write_atomic(&self.directory.join(DATA_FILE), &store, true)?;
        Ok(store)
    }

    pub fn import(&self, path: &Path) -> Result<PathBuf> {
        let incoming = deserialize(open_regular(path).context("Could not open the import file")?)
            .context("Invalid import file")?;
        let _lock = self.lock(LOCK_FILE)?;
        let backup = self.backup_state(&self.load()?)?;
        write_atomic(&self.directory.join(DATA_FILE), &incoming, true)?;
        Ok(backup)
    }

    pub fn export(&self, path: &Path, overwrite: bool) -> Result<()> {
        let directory = path
            .parent()
            .filter(|dir| !dir.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let name = path.file_name().context("Expected an export filename")?;
        if self.exists()? && fs::canonicalize(directory)? == fs::canonicalize(&self.directory)? {
            ensure!(
                name != DATA_FILE && name != LOCK_FILE && name != LISTENER_LOCK,
                "Choose an export file outside the internal profile files"
            );
        }
        write_atomic(path, &self.load()?, overwrite)
    }

    pub fn backup(&self) -> Result<PathBuf> {
        let _lock = self.lock(LOCK_FILE)?;
        self.backup_state(&self.load()?)
    }

    pub fn try_listener_lock(&self) -> Result<File> {
        let file = self.open_lock(LISTENER_LOCK)?;
        file.try_lock()
            .context("Another listener is already running or the listener lock is unavailable")?;
        Ok(file)
    }

    fn backup_state(&self, store: &Store) -> Result<PathBuf> {
        let directory = self.directory.join(BACKUPS);
        private_directory(&directory)?;
        let time = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let path = directory.join(format!("profiles-{time}-{}.json", Uuid::new_v4()));
        write_atomic(&path, store, false)?;
        Ok(path)
    }

    fn exists(&self) -> Result<bool> {
        match fs::symlink_metadata(&self.directory) {
            Ok(metadata) => {
                ensure!(metadata.is_dir(), "Data directory must be a real directory");
                ensure_private_owner(&metadata)?;
                Ok(true)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error).context("Could not inspect the data directory"),
        }
    }

    fn open_lock(&self, lock_name: &str) -> Result<File> {
        private_directory(&self.directory)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.directory.join(lock_name))
            .context("Could not open the profile lock")?;
        ensure!(
            file.metadata()?.is_file(),
            "The profile lock must be a regular file"
        );
        ensure_private_owner(&file.metadata()?)?;
        Ok(file)
    }

    fn lock(&self, lock_name: &str) -> Result<File> {
        let file = self.open_lock(lock_name)?;
        file.lock().context("Could not lock the profile data")?;
        Ok(file)
    }
}

fn private_directory(path: &Path) -> Result<()> {
    DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(path)
        .context("Could not create the data directory")?;
    let metadata = fs::symlink_metadata(path)?;
    ensure!(metadata.is_dir(), "Data directory must be a real directory");
    ensure_private_owner(&metadata)
}

fn ensure_private_owner(metadata: &Metadata) -> Result<()> {
    // geteuid has no arguments and cannot access application memory.
    let owner = unsafe { libc::geteuid() };
    ensure!(
        metadata.uid() == owner && metadata.mode() & 0o022 == 0,
        "Profile files and directories must be owned by this user and writable only by the owner"
    );
    Ok(())
}

fn open_regular(path: &Path) -> std::io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Expected a regular JSON file",
        ));
    }
    Ok(file)
}

fn deserialize(file: File) -> Result<Store> {
    let mut data = Vec::new();
    file.take(LIMIT as u64 + 1).read_to_end(&mut data)?;
    ensure!(data.len() <= LIMIT, "Profile file exceeds 2 MiB");
    let mut store: Store = serde_json::from_slice(&data)?;
    store.validate()?;
    Ok(store)
}

fn write_atomic(path: &Path, store: &Store, overwrite: bool) -> Result<()> {
    let directory = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file =
        NamedTempFile::new_in(directory).context("Could not create a private temporary file")?;
    let data = serde_json::to_vec_pretty(store)?;
    ensure!(data.len() < LIMIT, "Profile file exceeds 2 MiB");
    file.write_all(&data)?;
    file.write_all(b"\n")?;
    file.as_file().sync_all()?;
    if overwrite {
        if fs::symlink_metadata(path).is_ok_and(|meta| !meta.is_file()) {
            bail!("Refusing to replace a symbolic link or non-regular file");
        }
        file.persist(path)
            .context("Could not replace the profile file")?;
    } else {
        file.persist_noclobber(path)
            .context("Could not save a new file at the destination")?;
    }
    Ok(())
}
