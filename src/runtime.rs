use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::task::JoinSet;
use tokio::time::{MissedTickBehavior, interval};

use crate::action::Action;
use crate::desktop::{Compositor, Session};
use crate::portal::{Portal, PortalSignal};
use crate::shortcut::Shortcut;
use crate::store::{Binding, Repository, Store};
use crate::x11;

const CONFIG_POLL: Duration = Duration::from_millis(500);

pub struct Registration {
    pub id: String,
    pub shortcut: Shortcut,
    pub description: String,
}

struct Plan<'a> {
    state: &'a Store,
    registrations: Vec<Registration>,
    has_focus: bool,
}

impl<'a> Plan<'a> {
    fn new(state: &'a Store, has_focus: bool) -> Result<Self> {
        let mut descriptions = BTreeMap::new();
        let mut skipped = 0;
        for profile in &state.profiles {
            if profile.name != state.active_profile && profile.focus_app.is_none() {
                continue;
            }
            for binding in &profile.bindings {
                if !has_focus && (profile.focus_app.is_some() || binding.app.is_some()) {
                    skipped += 1;
                    continue;
                }
                let shortcut = Shortcut::parse(&binding.shortcut)?;
                let canonical = shortcut.to_string();
                descriptions
                    .entry(shortcut)
                    .and_modify(|label| {
                        *label = format!("{canonical} actions by focused application")
                    })
                    .or_insert_with(|| binding.description.clone());
            }
        }
        if skipped > 0 {
            eprintln!(
                "{skipped} application-scoped bindings were skipped because focused application identity is unavailable"
            );
        }
        let registrations = descriptions
            .into_iter()
            .map(|(shortcut, description)| {
                let id = shortcut
                    .to_string()
                    .bytes()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                Registration {
                    id: format!("chord_{id}"),
                    shortcut,
                    description,
                }
            })
            .collect::<Vec<_>>();
        ensure!(
            !registrations.is_empty(),
            "No bindings can be registered for this session"
        );
        Ok(Self {
            state,
            registrations,
            has_focus,
        })
    }

    fn select(&self, index: usize, focused: Option<&str>) -> Option<&Binding> {
        let profile = if let Some(app) = focused {
            self.state.profiles.iter().find(|profile| {
                profile
                    .focus_app
                    .as_ref()
                    .is_some_and(|scope| scope.eq_ignore_ascii_case(app))
            })
        } else {
            None
        }
        .or_else(|| self.state.profile(&self.state.active_profile).ok())?;
        let chord = self.registrations[index].shortcut.to_string();
        if let Some(app) = focused
            && let Some(scoped) = profile.bindings.iter().find(|binding| {
                binding.shortcut == chord
                    && binding
                        .app
                        .as_ref()
                        .is_some_and(|scope| scope.eq_ignore_ascii_case(app))
            })
        {
            return Some(scoped);
        }
        profile
            .bindings
            .iter()
            .find(|binding| binding.shortcut == chord && binding.app.is_none())
    }

    fn inspect_focus(&self, index: usize) -> bool {
        if !self.has_focus {
            return false;
        }
        let chord = self.registrations[index].shortcut.to_string();
        self.state
            .profiles
            .iter()
            .any(|profile| profile.focus_app.is_some())
            || self
                .state
                .profile(&self.state.active_profile)
                .is_ok_and(|profile| {
                    profile
                        .bindings
                        .iter()
                        .any(|binding| binding.shortcut == chord && binding.app.is_some())
                })
    }
}

struct Stop {
    int: Signal,
    term: Signal,
}

impl Stop {
    fn new() -> Result<Self> {
        Ok(Self {
            int: signal(SignalKind::interrupt())?,
            term: signal(SignalKind::terminate())?,
        })
    }

    async fn next(&mut self) {
        tokio::select! { _ = self.int.recv() => {}, _ = self.term.recv() => {} }
    }
}

pub async fn listen(repository: &Repository) -> Result<()> {
    let _lock = repository.try_listener_lock()?;
    let state = repository.load()?;
    let session = Session::detect();
    let compositor =
        Compositor::detect(session).filter(|compositor| compositor.focused_app().is_ok());
    let mut stop = Stop::new()?;
    match session {
        Session::Wayland => listen_portal(repository, &state, compositor, &mut stop).await,
        Session::X11 => listen_x11(repository, &state, compositor, &mut stop).await,
        Session::Unknown => bail!("No supported Linux desktop session was detected"),
    }
}

fn verify_snapshot(repository: &Repository, approved: &Store) -> Result<()> {
    let current = repository
        .load()
        .context("Could not recheck approved profiles")?;
    ensure!(
        &current == approved,
        "Profiles changed. Review them and restart the shortcut listener"
    );
    Ok(())
}

fn queue_action(actions: &mut JoinSet<Result<()>>, action: Action, token: Option<String>) -> bool {
    if actions.is_empty() {
        actions.spawn(async move { action.execute(token.as_deref()).await });
        true
    } else {
        false
    }
}

fn report_action(result: Option<std::result::Result<Result<()>, tokio::task::JoinError>>) {
    if let Some(Ok(Err(error))) = result {
        eprintln!("Shortcut action failed: {error:#}");
    } else if let Some(Err(error)) = result {
        eprintln!("Shortcut action task exited: {error}");
    }
}

async fn listen_portal(
    repository: &Repository,
    state: &Store,
    compositor: Option<Compositor>,
    stop: &mut Stop,
) -> Result<()> {
    let plan = Plan::new(state, compositor.is_some())?;
    let mut portal = tokio::select! {
        result = Portal::open(&plan.registrations) => result?,
        _ = stop.next() => return Ok(()),
    };
    let ids: HashMap<_, _> = plan
        .registrations
        .iter()
        .enumerate()
        .map(|(index, entry)| (entry.id.as_str(), index))
        .collect();
    let mut actions = JoinSet::new();
    let mut changes = interval(CONFIG_POLL);
    changes.set_missed_tick_behavior(MissedTickBehavior::Skip);
    eprintln!("Shortcut listener is active through the desktop portal");
    let result = async {
        loop {
            tokio::select! {
                _ = stop.next() => break,
                _ = changes.tick() => verify_snapshot(repository, state)?,
                result = actions.join_next(), if !actions.is_empty() => report_action(result),
                signal = portal.next() => {
                    let (id, token) = match signal? {
                        PortalSignal::Activated { id, token } => (id, token),
                        PortalSignal::Ignored => continue,
                        PortalSignal::Closed => break,
                    };
                    let Some(&index) = ids.get(id.as_str()) else { continue };
                    verify_snapshot(repository, state)?;
                    let focused = if plan.inspect_focus(index) {
                        let Some(compositor) = compositor.as_ref() else { continue };
                        let Ok(focused) = compositor.focused_app() else { continue };
                        focused
                    } else { None };
                    if let Some(binding) = plan.select(index, focused.as_deref()) {
                        queue_action(&mut actions, binding.action.clone(), token);
                    }
                }
            }
        }
        Ok(())
    }
    .await;
    actions.shutdown().await;
    portal.close().await;
    result
}

async fn listen_x11(
    repository: &Repository,
    state: &Store,
    compositor: Option<Compositor>,
    stop: &mut Stop,
) -> Result<()> {
    let mut listener = x11::Listener::open()?;
    let plan = Plan::new(state, listener.ewmh || compositor.is_some())?;
    ensure!(
        listener.install(&plan.registrations)? > 0,
        "No bindings map to the active keyboard layout"
    );
    let mut actions = JoinSet::new();
    let mut changes = interval(CONFIG_POLL);
    let mut events = interval(Duration::from_millis(15));
    let mut group = interval(Duration::from_millis(200));
    for ticker in [&mut changes, &mut events, &mut group] {
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    }
    eprintln!("Shortcut listener is active through X11 passive grabs");
    loop {
        tokio::select! {
            _ = stop.next() => return Ok(()),
            _ = changes.tick() => verify_snapshot(repository, state)?,
            _ = group.tick() => listener.refresh_group(&plan.registrations)?,
            result = actions.join_next(), if !actions.is_empty() => report_action(result),
            _ = events.tick() => {
                for _ in 0..32 {
                    match listener.poll(&plan.registrations)? {
                        x11::Input::Activation { index, event } => {
                            verify_snapshot(repository, state)?;
                            let focused = if plan.inspect_focus(index) {
                                if let Some(compositor) = compositor.as_ref() { compositor.focused_app() }
                                else { listener.focused_app() }
                            } else { Ok(None) };
                            let handled = focused.ok().and_then(|app| plan.select(index, app.as_deref()))
                                .is_some_and(|binding| queue_action(&mut actions, binding.action.clone(), None));
                            listener.resolve(event, handled)?;
                        }
                        x11::Input::Other => {},
                        x11::Input::Idle => break,
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Profile;

    fn binding(id: &str, chord: &str, app: Option<&str>) -> Binding {
        Binding::new(
            id.into(),
            chord.into(),
            id.into(),
            app.map(str::to_owned),
            Action::Command {
                argv: vec!["/bin/true".into()],
            },
        )
    }

    #[test]
    fn app_scope_and_focus_profiles_have_deterministic_precedence() {
        let mut state = Store::default();
        state.profiles[0].bindings = vec![
            binding("fallback", "Ctrl+A", None),
            binding("scoped", "Ctrl+A", Some("Browser")),
            binding("fallback-c", "Ctrl+C", None),
        ];
        state.profiles.push(Profile {
            name: "Editor".into(),
            focus_app: Some("com.example.Editor".into()),
            bindings: vec![
                binding("editor", "Ctrl+A", None),
                binding("editor-b", "Ctrl+B", None),
            ],
        });
        state.validate().unwrap();
        let plan = Plan::new(&state, true).unwrap();
        assert_eq!(plan.registrations.len(), 3);
        assert_eq!(plan.select(0, None).unwrap().id, "fallback");
        assert_eq!(plan.select(0, Some("browser")).unwrap().id, "scoped");
        assert_eq!(
            plan.select(0, Some("COM.EXAMPLE.EDITOR")).unwrap().id,
            "editor"
        );
        assert!(plan.select(1, Some("Browser")).is_none());
        assert!(plan.select(2, Some("com.example.Editor")).is_none());
        let global_only = Plan::new(&state, false).unwrap();
        assert_eq!(global_only.registrations.len(), 2);
        assert!(!global_only.inspect_focus(0));
    }
}
