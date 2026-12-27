use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tokio::time::timeout;
use zbus::zvariant::Value;

use crate::desktop::bus;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Launch { argv: Vec<String> },
    Command { argv: Vec<String> },
    Event { name: String },
    Sequence { steps: Vec<Step> },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Step {
    Launch { argv: Vec<String> },
    Command { argv: Vec<String> },
    Event { name: String },
}

impl Action {
    pub fn argv(&self) -> &[String] {
        match self {
            Self::Launch { argv } | Self::Command { argv } => argv,
            Self::Event { .. } | Self::Sequence { .. } => &[],
        }
    }

    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Launch { argv } | Self::Command { argv } => validate_argv(argv),
            Self::Event { name } => validate_event(name),
            Self::Sequence { steps } => {
                ensure!(
                    (1..=12).contains(&steps.len()),
                    "A sequence needs 1 to 12 steps"
                );
                for step in steps {
                    match step {
                        Step::Launch { argv } | Step::Command { argv } => validate_argv(argv)?,
                        Step::Event { name } => validate_event(name)?,
                    }
                }
                Ok(())
            }
        }
    }

    pub async fn execute(&self, token: Option<&str>) -> Result<()> {
        self.validate()?;
        match self {
            Self::Launch { argv } => execute_argv(argv, false, token).await,
            Self::Command { argv } => execute_argv(argv, true, None).await,
            Self::Event { name } => notify(name).await,
            Self::Sequence { steps } => {
                let mut token = token;
                for (index, step) in steps.iter().enumerate() {
                    let result = match step {
                        Step::Launch { argv } => execute_argv(argv, false, token.take()).await,
                        Step::Command { argv } => execute_argv(argv, true, None).await,
                        Step::Event { name } => notify(name).await,
                    };
                    result.with_context(|| format!("Sequence step {} failed", index + 1))?;
                }
                Ok(())
            }
        }
    }
}

fn validate_argv(argv: &[String]) -> Result<()> {
    let Some(executable) = argv.first() else {
        anyhow::bail!("An action needs an executable");
    };
    ensure!(
        Path::new(executable).is_absolute() && executable.len() > 1,
        "The executable must be an absolute path"
    );
    ensure!(argv.len() <= 64, "An action supports at most 64 arguments");
    ensure!(
        argv.iter()
            .all(|arg| arg.len() <= 8192 && !arg.contains('\0'))
            && argv.iter().map(String::len).sum::<usize>() <= 65_536,
        "Action arguments exceed their size limit or contain a NUL byte"
    );
    Ok(())
}

fn validate_event(name: &str) -> Result<()> {
    ensure!(
        !name.trim().is_empty() && name.len() <= 180 && !name.chars().any(char::is_control),
        "An event needs a printable name up to 180 bytes"
    );
    Ok(())
}

async fn execute_argv(argv: &[String], wait: bool, token: Option<&str>) -> Result<()> {
    let mut command = Command::new(&argv[0]);
    command
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_remove("XDG_ACTIVATION_TOKEN")
        .env_remove("DESKTOP_STARTUP_ID")
        .kill_on_drop(wait);
    if let Some(token) = token {
        command.env("XDG_ACTIVATION_TOKEN", token);
    }
    let mut child = command
        .spawn()
        .context("Could not start the selected executable")?;
    if wait {
        let status = timeout(COMMAND_TIMEOUT, child.wait())
            .await
            .context("Command timed out after 30 seconds")??;
        ensure!(status.success(), "Command failed with {status}");
    }
    Ok(())
}

async fn notify(name: &str) -> Result<()> {
    let connection = bus()
        .await
        .context("Notifications require a desktop session bus")?;
    let message = connection
        .call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "KeyBindAtlas",
                0_u32,
                "",
                "KeyBindAtlas event",
                name.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;"),
                Vec::<&str>::new(),
                HashMap::<&str, Value<'_>>::new(),
                -1_i32,
            ),
        )
        .await
        .context("Could not deliver the desktop notification")?;
    let _: u32 = message.body().deserialize()?;
    Ok(())
}
