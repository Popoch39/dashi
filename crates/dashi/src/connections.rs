//! The Connection the app remembers: the URL of its Server in the preferences, its API key in the
//! system keyring and nowhere else.
//!
//! Everything that asks a Server with the key goes through [`ask_server`], so that a key it no
//! longer accepts always leads to the same place.

use std::sync::Arc;

use gpui_kit::{App, AppContext as _, Context, Entity, EventEmitter, Global, Task};
use tokio::sync::oneshot;
use umami::{Error, ServerUrl};

use crate::{
    environment::Environment,
    preferences::Preferences,
    services::{credential_store::CredentialStore, runtime_bridge::RuntimeBridge, worker::Worker},
};

/// What happens to the Connection.
pub enum ConnectionEvent {
    /// The Server no longer accepts the API key.
    KeyRefused,
    /// The user disconnected.
    Forgotten,
    /// The user disconnected, but the API key may still be in the keyring.
    KeyNotErased,
}

/// The Connection remembered across launches. One entity, shared by the whole app: it notifies
/// when the keyring turns out to be missing, works again, or may still hold a key it should not.
pub struct Connections {
    keyring: Worker<Arc<dyn CredentialStore>>,
    is_keyring_available: bool,
    /// The Server the user left for another, whose API key may still be in the keyring.
    left_with_key: Option<ServerUrl>,
}

impl EventEmitter<ConnectionEvent> for Connections {}

struct GlobalConnections(Entity<Connections>);

impl Global for GlobalConnections {}

impl Connections {
    /// Makes it reachable from the whole app.
    ///
    /// # Errors
    ///
    /// When the thread of the keyring cannot start.
    pub fn install(cx: &mut App) -> anyhow::Result<()> {
        let credentials = cx.global::<Environment>().credentials.clone();
        let keyring = Worker::start("keyring", credentials)?;
        let connections = cx.new(|cx| {
            // The last key saved or erased has to be so before the app is gone.
            cx.on_app_quit(|connections: &mut Self, _| {
                let done = connections.keyring.run(|_| ());
                async move {
                    done.await.ok();
                }
            })
            .detach();
            Self {
                keyring,
                is_keyring_available: true,
                left_with_key: None,
            }
        });
        cx.set_global(GlobalConnections(connections));
        Ok(())
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<GlobalConnections>().0.clone()
    }

    /// Whether the keyring keeps the API key, as far as its last operation tells.
    pub fn is_keyring_available(&self) -> bool {
        self.is_keyring_available
    }

    /// The Server the user left for another, if its API key may still be in the keyring.
    pub fn left_with_key(&self) -> Option<&ServerUrl> {
        self.left_with_key.as_ref()
    }

    /// The user knows about the API key that may still be in the keyring.
    pub fn acknowledge_key_left(&mut self, cx: &mut Context<Self>) {
        if self.left_with_key.take().is_some() {
            cx.notify();
        }
    }

    /// Remembers the Connection to `server` in place of any other.
    pub fn remember(&mut self, server: &ServerUrl, api_key: &str, cx: &mut Context<Self>) {
        if let Some(previous) = Preferences::server(cx)
            && previous != *server
        {
            self.erase_key(previous, Self::tell_key_left, cx);
        }
        if self.left_with_key.as_ref() == Some(server) {
            // Its key belongs there again.
            self.acknowledge_key_left(cx);
        }
        Preferences::set_server(Some(server), cx);
        let (account, api_key) = (account(server), api_key.trim().to_owned());
        let saved = self
            .keyring
            .run(move |keyring| keyring.save(&account, &api_key));
        cx.spawn(async move |connections, cx| {
            let saved = outcome(saved).await;
            connections
                .update(cx, |connections, cx| {
                    connections.set_keyring_available(saved.is_some(), cx);
                })
                .ok();
        })
        .detach();
    }

    /// The API key of the Connection to `server`; none when the keyring has none, or is missing.
    pub fn api_key(&self, server: &ServerUrl, cx: &mut Context<Self>) -> Task<Option<String>> {
        let account = account(server);
        let loaded = self.keyring.run(move |keyring| keyring.load(&account));
        cx.spawn(async move |connections, cx| {
            let loaded = outcome(loaded).await;
            connections
                .update(cx, |connections, cx| {
                    connections.set_keyring_available(loaded.is_some(), cx);
                })
                .ok();
            loaded.flatten()
        })
    }

    /// Disconnects: erases the API key and forgets the Server.
    pub fn forget(&mut self, cx: &mut Context<Self>) {
        if let Some(server) = Preferences::server(cx) {
            self.erase_key(
                server,
                |_, _, cx| cx.emit(ConnectionEvent::KeyNotErased),
                cx,
            );
        }
        self.acknowledge_key_left(cx);
        Preferences::set_server(None, cx);
        cx.emit(ConnectionEvent::Forgotten);
    }

    fn tell_key_left(&mut self, server: ServerUrl, cx: &mut Context<Self>) {
        self.left_with_key = Some(server);
        cx.notify();
    }

    /// Erases the API key of `server`, or calls `tell` when it may still be there. Even a keyring
    /// that was missing until now may hold one, from an earlier launch.
    fn erase_key(
        &self,
        server: ServerUrl,
        tell: fn(&mut Self, ServerUrl, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) {
        let account = account(&server);
        let erased = self.keyring.run(move |keyring| keyring.delete(&account));
        cx.spawn(async move |connections, cx| {
            if outcome(erased).await.is_none() {
                connections
                    .update(cx, |connections, cx| tell(connections, server, cx))
                    .ok();
            }
        })
        .detach();
    }

    fn set_keyring_available(&mut self, is_available: bool, cx: &mut Context<Self>) {
        if self.is_keyring_available != is_available {
            self.is_keyring_available = is_available;
            cx.notify();
        }
    }
}

/// Runs `request`, which asks a Server, then applies its answer to the entity. When the Server
/// refuses the API key, the user has to give another one instead: `apply` is not called.
///
/// The caller keeps the returned task, as with [`RuntimeBridge::load`].
pub fn ask_server<E: 'static, T: Send + 'static>(
    request: impl Future<Output = Result<T, Error>> + Send + 'static,
    apply: impl FnOnce(&mut E, Result<T, Error>, &mut Context<E>) + 'static,
    cx: &mut Context<E>,
) -> Task<()> {
    RuntimeBridge::load(
        request,
        |entity, answer, cx| match answer {
            Err(Error::Unauthorized) => report_refused_key(cx),
            answer => apply(entity, answer, cx),
        },
        cx,
    )
}

/// Says that the Server no longer accepts the API key, which leads to the Connection form.
pub fn report_refused_key(cx: &mut App) {
    Connections::global(cx).update(cx, |_, cx| cx.emit(ConnectionEvent::KeyRefused));
}

/// What the keyring files the API key of `server` under.
fn account(server: &ServerUrl) -> String {
    server.to_string()
}

/// The result of an operation on the keyring; none when it failed.
async fn outcome<T>(result: oneshot::Receiver<keyring::Result<T>>) -> Option<T> {
    match result.await {
        Ok(Ok(value)) => Some(value),
        Ok(Err(error)) => {
            // Its text names the problem, never the key.
            eprintln!("Dashi cannot use the system keyring: {error}");
            None
        }
        // The thread of the keyring died, and said why.
        Err(_) => None,
    }
}
