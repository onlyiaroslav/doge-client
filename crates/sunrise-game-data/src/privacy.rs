//! Doge Client: what may stand between the player and a server below the game. The game itself
//! puts nothing there and answers as Sunrise does; the official OpSec mod
//! (official-mods/doge_opsec) stands guard once the player installs it.
use std::{
    net::{SocketAddr, ToSocketAddrs},
    sync::OnceLock,
};

/// What a server tried, for the player to read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attempt {
    /// A resource pack at an address of the player's own network.
    LocalPack(String),
    /// Text made of a key only this client or its mods have.
    Key(String),
    /// A question on a channel Minecraft does not have.
    Channel(String),
}

pub trait Guard: Send + Sync {
    /// A connection begins: `server` is the address joined, `None` the game's own world.
    fn joining(&self, server: Option<&str>);
    /// Whether the connection open now answers as Minecraft's own client.
    fn answers_plain(&self) -> bool;
    /// Whether what goes back to the server names default keys and none of a mod's strings.
    fn hides_keys(&self) -> bool;
    fn tried(&self, attempt: Attempt);
    /// The addresses of `host:port` a server's pack may be fetched from. Every request asks, a
    /// redirect's too.
    fn resolve_for_pack(&self, host: &str) -> std::io::Result<Vec<SocketAddr>>;
}

static GUARD: OnceLock<&'static dyn Guard> = OnceLock::new();

/// `guard` from now on; the first one stays.
pub fn stand_guard(guard: &'static dyn Guard) {
    let _ = GUARD.set(guard);
}

fn guard() -> Option<&'static dyn Guard> {
    GUARD.get().copied()
}

pub fn joining(server: Option<&str>) {
    if let Some(guard) = guard() {
        guard.joining(server);
    }
}

pub fn answers_plain() -> bool {
    guard().is_some_and(Guard::answers_plain)
}

pub fn hides_keys() -> bool {
    guard().is_some_and(Guard::hides_keys)
}

pub fn tried(attempt: Attempt) {
    if let Some(guard) = guard() {
        guard.tried(attempt);
    }
}

pub fn resolve_for_pack(host: &str) -> std::io::Result<Vec<SocketAddr>> {
    match guard() {
        Some(guard) => guard.resolve_for_pack(host),
        None => Ok(host.to_socket_addrs()?.collect()),
    }
}
