mod action;
mod desktop;
mod portal;
mod runtime;
mod shortcut;
mod store;
mod x11;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use action::Action;
use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use store::{Binding, Profile, Repository};
use uuid::Uuid;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List saved profiles and their shortcut actions.
    List,
    /// Show capabilities and known conflicts for this desktop session.
    Status,
    /// Create, select, scope, or delete a profile.
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    /// Create a binding or atomically replace one by ID.
    Bind {
        profile: String,
        shortcut: String,
        #[arg(long)]
        description: String,
        #[arg(
            long,
            required_unless_present = "action_json",
            conflicts_with = "action_json"
        )]
        exec: Option<String>,
        #[arg(long = "arg", allow_hyphen_values = true, requires = "exec")]
        arguments: Vec<String>,
        #[arg(long)]
        action_json: Option<String>,
        #[arg(long)]
        app: Option<String>,
        #[arg(long)]
        replace: Option<String>,
    },
    /// Delete a saved binding.
    Unbind {
        profile: String,
        id: String,
        #[arg(long)]
        confirm: bool,
    },
    /// Run a saved action once after reviewing it.
    Run {
        profile: String,
        id: String,
        #[arg(long)]
        expected_action: Option<String>,
        #[arg(long)]
        confirm: bool,
    },
    /// Apply the saved shortcut snapshot until it changes or the listener is stopped.
    Listen {
        #[arg(long)]
        confirm: bool,
    },
    /// Import a validated profile file and back up the current profiles.
    Import {
        file: PathBuf,
        #[arg(long)]
        confirm: bool,
    },
    /// Export the saved profiles to a private JSON file.
    Export {
        file: PathBuf,
        #[arg(long)]
        overwrite: bool,
    },
    /// Write a private timestamped profile backup.
    Backup,
}

#[derive(Subcommand)]
enum ProfileCommand {
    Create {
        name: String,
    },
    Activate {
        name: String,
    },
    Focus {
        name: String,
        #[arg(required_unless_present = "clear", conflicts_with = "clear")]
        app: Option<String>,
        #[arg(long)]
        clear: bool,
    },
    Delete {
        name: String,
        #[arg(long)]
        confirm: bool,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command).await.and_then(write_result) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn write_result(value: Value) -> Result<()> {
    let mut stdout = io::stdout().lock();
    serde_json::to_writer(&mut stdout, &value)?;
    writeln!(stdout)?;
    Ok(())
}

async fn run(command: Command) -> Result<Value> {
    let repository = Repository::from_env()?;
    let result = match command {
        Command::List => serde_json::to_value(repository.load()?)?,
        Command::Status => serde_json::to_value(desktop::status(&repository.load()?).await)?,
        Command::Profile { command } => edit_profile(&repository, command)?,
        Command::Bind {
            profile,
            shortcut,
            description,
            exec,
            arguments,
            action_json,
            app,
            replace,
        } => {
            let action = if let Some(data) = action_json {
                parse_action(&data)?
            } else {
                let executable = exec.context("Choose an executable or a typed action")?;
                let argv = std::iter::once(executable).chain(arguments).collect();
                Action::Command { argv }
            };
            let id = replace
                .clone()
                .unwrap_or_else(|| Uuid::new_v4().to_string());
            let binding = Binding::new(id.clone(), shortcut, description, app, action);
            repository.update(|store| {
                let profile = store.profile_mut(&profile)?;
                if let Some(id) = replace {
                    let current = profile
                        .bindings
                        .iter_mut()
                        .find(|binding| binding.id == id)
                        .context("Binding does not exist in this profile")?;
                    *current = binding;
                } else {
                    profile.bindings.push(binding);
                }
                Ok(())
            })?;
            json!({"message": "Binding saved", "id": id})
        }
        Command::Unbind {
            profile,
            id,
            confirm,
        } => {
            require_confirmation(confirm)?;
            repository.update(|store| {
                let profile = store.profile_mut(&profile)?;
                let index = profile
                    .bindings
                    .iter()
                    .position(|binding| binding.id == id)
                    .context("Binding does not exist in this profile")?;
                profile.bindings.remove(index);
                Ok(())
            })?;
            json!({"message": "Binding removed"})
        }
        Command::Run {
            profile,
            id,
            expected_action,
            confirm,
        } => {
            require_confirmation(confirm)?;
            let state = repository.load()?;
            let binding = state.binding(&profile, &id)?;
            if let Some(expected) = expected_action {
                ensure!(
                    parse_action(&expected)? == binding.action,
                    "Action changed after it was reviewed"
                );
            }
            binding.action.execute(None).await?;
            json!({"message": "Action completed"})
        }
        Command::Listen { confirm } => {
            require_confirmation(confirm)?;
            runtime::listen(&repository).await?;
            json!({"message": "Shortcut listener stopped"})
        }
        Command::Import { file, confirm } => {
            require_confirmation(confirm)?;
            let backup = repository.import(&file)?;
            json!({"message": "Profiles imported", "backup": backup.display().to_string()})
        }
        Command::Export { file, overwrite } => {
            repository.export(&file, overwrite)?;
            json!({"message": "Profiles exported", "path": file.display().to_string()})
        }
        Command::Backup => json!({"path": repository.backup()?.display().to_string()}),
    };
    Ok(result)
}

fn edit_profile(repository: &Repository, command: ProfileCommand) -> Result<Value> {
    let message = match command {
        ProfileCommand::Create { name } => {
            repository.update(|store| {
                store.profiles.push(Profile {
                    name,
                    focus_app: None,
                    bindings: vec![],
                });
                Ok(())
            })?;
            "Profile created"
        }
        ProfileCommand::Activate { name } => {
            repository.update(|store| {
                store.active_profile = name;
                Ok(())
            })?;
            "Profile activated"
        }
        ProfileCommand::Focus {
            name,
            app,
            clear: _,
        } => {
            repository.update(|store| {
                store.profile_mut(&name)?.focus_app = app;
                Ok(())
            })?;
            "Profile focus rule updated"
        }
        ProfileCommand::Delete { name, confirm } => {
            require_confirmation(confirm)?;
            repository.update(|store| {
                ensure!(
                    store.active_profile != name,
                    "Activate another fallback profile first"
                );
                let index = store
                    .profiles
                    .iter()
                    .position(|profile| profile.name == name)
                    .context("Profile does not exist")?;
                store.profiles.remove(index);
                Ok(())
            })?;
            "Profile deleted"
        }
    };
    Ok(json!({"message": message}))
}

fn parse_action(data: &str) -> Result<Action> {
    ensure!(data.len() <= 128 * 1024, "Action JSON exceeds 128 KiB");
    let action: Action = serde_json::from_str(data).context("Invalid action JSON")?;
    action.validate()?;
    Ok(action)
}

fn require_confirmation(confirm: bool) -> Result<()> {
    ensure!(
        confirm,
        "This operation requires explicit --confirm after review"
    );
    Ok(())
}
