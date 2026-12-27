use std::collections::{HashMap, HashSet};
use std::num::NonZeroUsize;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use futures_util::StreamExt;
use tokio::time::timeout;
use uuid::Uuid;
use zbus::message::Type;
use zbus::{
    Connection, MatchRule, Message, MessageStream, ObjectPath, OwnedObjectPath, OwnedVariant,
    Variant, fdo,
};

use crate::desktop::{Support, bus};
use crate::runtime::Registration;

const SERVICE: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";
const SESSION: &str = "org.freedesktop.portal.Session";
const METHOD_TIMEOUT: Duration = Duration::from_secs(4);
const APPROVAL_TIMEOUT: Duration = Duration::from_secs(180);

type Properties = HashMap<String, OwnedVariant>;
type ShortcutList = Vec<(String, Properties)>;

pub async fn availability() -> (Support, &'static str) {
    let Ok(connection) = bus().await else {
        return (Support::Unavailable, "The session bus is unavailable");
    };
    let result = connection
        .call_method(
            Some(SERVICE),
            PATH,
            Some("org.freedesktop.DBus.Properties"),
            "Get",
            &(SHORTCUTS, "version"),
        )
        .await;
    match result {
        Ok(reply) => {
            let version = reply
                .body()
                .deserialize::<OwnedVariant>()
                .ok()
                .and_then(|value| u32::try_from(value).ok());
            if version.is_some_and(|version| version >= 1) {
                (
                    Support::ApprovalRequired,
                    "The portal exposes global shortcuts. Approval and the actual trigger are managed by the desktop.",
                )
            } else {
                (
                    Support::Unsupported,
                    "The desktop does not expose a supported GlobalShortcuts version",
                )
            }
        }
        Err(zbus::Error::FDO(error))
            if matches!(
                *error,
                fdo::Error::UnknownInterface(_)
                    | fdo::Error::UnknownMethod(_)
                    | fdo::Error::UnknownProperty(_)
                    | fdo::Error::InvalidArgs(_)
            ) =>
        {
            (
                Support::Unsupported,
                "The installed desktop portal has no GlobalShortcuts interface",
            )
        }
        Err(_) => (Support::Unavailable, "The desktop portal is unavailable"),
    }
}

pub struct Portal {
    connection: Connection,
    session: OwnedObjectPath,
    signals: MessageStream,
    closed: MessageStream,
    ownership: MessageStream,
    accepted: HashSet<String>,
    pressed: HashSet<String>,
}

pub enum PortalSignal {
    Activated { id: String, token: Option<String> },
    Ignored,
    Closed,
}

impl Portal {
    pub async fn open(registrations: &[Registration]) -> Result<Self> {
        let connection = timeout(
            METHOD_TIMEOUT,
            zbus::connection::Builder::session()
                .method_timeout(METHOD_TIMEOUT)
                .build(),
        )
        .await
        .context("Desktop portal connection timed out")??;
        let mut responses = subscribe(&connection, REQUEST, Some("Response"), None).await?;
        let mut requests = HashMap::new();
        requests.insert("handle_token", Variant::new(token()));
        requests.insert("session_handle_token", Variant::new(token()));
        let created = connection
            .call_method(
                Some(SERVICE),
                PATH,
                Some(SHORTCUTS),
                "CreateSession",
                &(requests,),
            )
            .await
            .context("The desktop portal could not create a global shortcut session")?;
        let handle = created.body().deserialize::<OwnedObjectPath>()?;
        let response = receive_response(&mut responses, &handle, METHOD_TIMEOUT).await?;
        let session = session_handle(&response)?;
        let signals = subscribe(&connection, SHORTCUTS, None, Some(PATH)).await?;
        let closed =
            subscribe(&connection, SESSION, Some("Closed"), Some(session.as_str())).await?;
        let ownership_rule = MatchRule::builder()
            .msg_type(Type::Signal)
            .sender("org.freedesktop.DBus")
            .path("/org/freedesktop/DBus")
            .interface("org.freedesktop.DBus")
            .member("NameOwnerChanged")
            .add_arg(SERVICE)
            .build()?;
        let ownership =
            MessageStream::for_match_rule(ownership_rule, &connection, NonZeroUsize::new(8))
                .await?;
        let mut portal = Self {
            connection,
            session,
            signals,
            closed,
            ownership,
            accepted: HashSet::new(),
            pressed: HashSet::new(),
        };
        if let Err(error) = portal.bind(registrations, &mut responses).await {
            portal.close().await;
            return Err(error);
        }
        Ok(portal)
    }

    async fn bind(
        &mut self,
        registrations: &[Registration],
        responses: &mut MessageStream,
    ) -> Result<()> {
        let shortcuts: Vec<_> = registrations
            .iter()
            .map(|registration| {
                let options = HashMap::from([
                    (
                        "description",
                        Variant::new(registration.description.as_str()),
                    ),
                    (
                        "preferred_trigger",
                        Variant::new(registration.shortcut.portal_trigger()),
                    ),
                ]);
                (registration.id.as_str(), options)
            })
            .collect();
        let options = HashMap::from([("handle_token", Variant::new(token()))]);
        let request = self
            .connection
            .call_method(
                Some(SERVICE),
                PATH,
                Some(SHORTCUTS),
                "BindShortcuts",
                &(&self.session, shortcuts, "", options),
            )
            .await
            .context("The desktop portal rejected shortcut registration")?;
        let handle = request.body().deserialize::<OwnedObjectPath>()?;
        let response = receive_response(responses, &handle, APPROVAL_TIMEOUT).await?;
        let shortcuts = response
            .get("shortcuts")
            .context("The portal returned no shortcut list")?;
        self.accepted = shortcuts_from_value(shortcuts)?
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let count = registrations
            .iter()
            .filter(|registration| self.accepted.contains(&registration.id))
            .count();
        ensure!(
            count > 0,
            "The desktop portal approved no requested shortcuts"
        );
        if count < registrations.len() {
            eprintln!(
                "The desktop portal approved {count} of {} requested shortcuts",
                registrations.len()
            );
        }
        Ok(())
    }

    pub async fn next(&mut self) -> Result<PortalSignal> {
        let signal = tokio::select! {
            signal = self.signals.next() => signal,
            _ = self.closed.next() => return Ok(PortalSignal::Closed),
            _ = self.ownership.next() => return Ok(PortalSignal::Closed),
        };
        let message = signal.context("Desktop portal signal stream ended")??;
        match message.header().member().map(|member| member.as_str()) {
            Some("Activated" | "Deactivated") => {
                let (session, id, _, options): (OwnedObjectPath, String, u64, Properties) =
                    message.body().deserialize()?;
                if session != self.session || !self.accepted.contains(&id) {
                    return Ok(PortalSignal::Ignored);
                }
                if message
                    .header()
                    .member()
                    .is_some_and(|name| name.as_str() == "Deactivated")
                {
                    self.pressed.remove(&id);
                } else if self.pressed.insert(id.clone()) {
                    let token = options
                        .get("activation_token")
                        .and_then(|value| <&str>::try_from(value).ok())
                        .filter(|value| {
                            !value.is_empty() && value.len() <= 4096 && !value.contains('\0')
                        })
                        .map(str::to_owned);
                    return Ok(PortalSignal::Activated { id, token });
                }
            }
            Some("ShortcutsChanged") => {
                let (session, shortcuts): (OwnedObjectPath, ShortcutList) =
                    message.body().deserialize()?;
                if session == self.session {
                    self.accepted = shortcuts.into_iter().map(|(id, _)| id).collect();
                    self.pressed.retain(|id| self.accepted.contains(id));
                }
            }
            _ => {}
        }
        Ok(PortalSignal::Ignored)
    }

    pub async fn close(&self) {
        let _ = self
            .connection
            .call_method(
                Some(SERVICE),
                self.session.as_str(),
                Some(SESSION),
                "Close",
                &(),
            )
            .await;
    }
}

fn token() -> String {
    format!("keybindatlas_{}", Uuid::new_v4().simple())
}

async fn subscribe(
    connection: &Connection,
    interface: &str,
    member: Option<&str>,
    path: Option<&str>,
) -> Result<MessageStream> {
    let mut builder = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(SERVICE)
        .interface(interface);
    if let Some(member) = member {
        builder = builder.member(member);
    }
    if let Some(path) = path {
        builder = builder.path(path);
    }
    Ok(MessageStream::for_match_rule(builder.build()?, connection, NonZeroUsize::new(128)).await?)
}

async fn receive_response(
    stream: &mut MessageStream,
    handle: &OwnedObjectPath,
    wait: Duration,
) -> Result<Properties> {
    timeout(wait, async {
        while let Some(message) = stream.next().await {
            let message: Message = message?;
            if message
                .header()
                .path()
                .is_none_or(|path| path.as_str() != handle.as_str())
            {
                continue;
            }
            let (code, response): (u32, Properties) = message.body().deserialize()?;
            return match code {
                0 => Ok(response),
                1 => anyhow::bail!("Desktop shortcut approval was canceled"),
                _ => anyhow::bail!("Desktop shortcut request failed with response code {code}"),
            };
        }
        bail!("The desktop portal stopped responding")
    })
    .await
    .context("The desktop portal request timed out")?
}

fn session_handle(response: &Properties) -> Result<OwnedObjectPath> {
    let value = response
        .get("session_handle")
        .context("The portal returned no session handle")?;
    if let Ok(path) = <&str>::try_from(value) {
        return Ok(OwnedObjectPath::try_from(path)?);
    }
    let path = <&ObjectPath<'_>>::try_from(value)?;
    Ok(OwnedObjectPath::try_from(path.as_str())?)
}

fn shortcuts_from_value(value: &OwnedVariant) -> Result<ShortcutList> {
    Ok(ShortcutList::try_from(value.try_clone()?)?)
}
