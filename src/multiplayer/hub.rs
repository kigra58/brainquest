//! Who is connected right now. Held in memory; matches themselves live in the database.
use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};
use tokio::sync::mpsc;

/// Messages a slow client may have waiting before new ones are dropped.
const BACKLOG: usize = 256;
/// Tabs one account may keep connected.
const MAX_CONNECTIONS: usize = 18;

/// What a connection is looking at.
#[derive(Clone, PartialEq, Debug)]
pub enum Room {
    None,
    Lobby,
    Match(String),
    /// The friends and notifications panel, open on every page.
    Social,
    Call(String),
}

struct Connection {
    tx: mpsc::Sender<String>,
    room: Room,
}

struct Peer {
    name: String,
    hidden: bool,
    connections: HashMap<u64, Connection>,
}

#[derive(Default)]
struct Inner {
    peers: HashMap<i64, Peer>,
    next: u64,
}

#[derive(Default)]
pub struct Hub {
    inner: Mutex<Inner>,
}

impl Hub {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn connect(&self, user: i64, name: &str) -> Option<(u64, mpsc::Receiver<String>)> {
        let mut inner = self.lock();
        inner.next += 1;
        let id = inner.next;
        let peer = inner.peers.entry(user).or_insert_with(|| Peer {
            name: name.to_string(),
            hidden: false,
            connections: HashMap::new(),
        });
        if peer.connections.len() >= MAX_CONNECTIONS {
            return None;
        }
        let (tx, rx) = mpsc::channel(BACKLOG);
        peer.connections.insert(id, Connection { tx, room: Room::None });
        Some((id, rx))
    }

    pub fn disconnect(&self, user: i64, id: u64) {
        let mut inner = self.lock();
        if let Some(peer) = inner.peers.get_mut(&user) {
            peer.connections.remove(&id);
            if peer.connections.is_empty() {
                inner.peers.remove(&user);
            }
        }
    }

    pub fn enter(&self, user: i64, id: u64, room: Room) {
        if let Some(c) = self.lock().peers.get_mut(&user).and_then(|p| p.connections.get_mut(&id)) {
            c.room = room;
        }
    }

    /// "Appear offline": the player stays connected but is not listed.
    pub fn set_hidden(&self, user: i64, hidden: bool) {
        if let Some(peer) = self.lock().peers.get_mut(&user) {
            peer.hidden = hidden;
        }
    }

    pub fn is_online(&self, user: i64) -> bool {
        self.lock().peers.get(&user).is_some_and(|p| !p.hidden)
    }

    pub fn is_connected(&self, user: i64) -> bool {
        self.lock().peers.contains_key(&user)
    }

    /// Visible players with their ids, sorted by name.
    pub fn visible(&self) -> Vec<(i64, String)> {
        let mut people: Vec<(i64, String)> = self
            .lock()
            .peers
            .iter()
            .filter(|(_, p)| !p.hidden)
            .map(|(&id, p)| (id, p.name.clone()))
            .collect();
        people.sort_unstable_by(|a, b| a.1.cmp(&b.1));
        people
    }

    /// Display names of visible players.
    pub fn online(&self) -> Vec<String> {
        let mut names: Vec<String> =
            self.lock().peers.values().filter(|p| !p.hidden).map(|p| p.name.clone()).collect();
        names.sort_unstable();
        names
    }

    /// Users with at least one connection in `room`.
    pub fn watchers(&self, room: &Room) -> Vec<i64> {
        self.lock()
            .peers
            .iter()
            .filter(|(_, p)| p.connections.values().any(|c| &c.room == room))
            .map(|(&id, _)| id)
            .collect()
    }

    /// Sends to every tab of `user` that is in `room`.
    pub fn send_in(&self, user: i64, room: &Room, message: &str) {
        if let Some(peer) = self.lock().peers.get(&user) {
            for c in peer.connections.values().filter(|c| &c.room == room) {
                let _ = c.tx.try_send(message.to_string());
            }
        }
    }

    pub fn send_to(&self, user: i64, connection: u64, message: &str) {
        if let Some(c) = self.lock().peers.get(&user).and_then(|p| p.connections.get(&connection)) {
            let _ = c.tx.try_send(message.to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_presence_across_tabs() {
        let hub = Hub::default();
        let (a, _rx_a) = hub.connect(1, "ada").unwrap();
        let (b, _rx_b) = hub.connect(1, "ada").unwrap();
        hub.disconnect(1, a);
        assert!(hub.is_online(1), "another tab is still open");
        hub.set_hidden(1, true);
        assert!(!hub.is_online(1) && hub.online().is_empty());
        hub.disconnect(1, b);
        assert!(hub.watchers(&Room::None).is_empty());
    }
}
