use crate::error::{Error, Result};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Handle for a `3dconnexion:3dmouse`. **A JSON string on the wire.**
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConnexionId(String);

impl ConnexionId {
    pub fn from_raw(s: String) -> Self {
        ConnexionId(s)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn to_value(&self) -> Value {
        json!(self.0)
    }
}

/// Handle for a `3dconnexion:3dcontroller`. **A JSON integer on the wire.**
///
/// Deliberately not convertible to or from `ConnexionId`: conflating the two is the
/// documented way to break a client that quotes one and not the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstanceId(u32);

impl InstanceId {
    /// Construct from a known-good value. Tests and reconnect paths need this;
    /// normal creation goes through `ObjectStore::create_controller`.
    pub fn from_raw(n: u32) -> Self {
        InstanceId(n)
    }
    pub fn get(&self) -> u32 {
        self.0
    }
    pub fn to_value(&self) -> Value {
        json!(self.0)
    }
    pub fn topic(&self) -> String {
        format!("3dconnexion:3dcontroller/{}", self.0)
    }
}

/// One navigable viewport within a connexion.
#[derive(Debug, Clone)]
pub struct Controller {
    pub connexion: ConnexionId,
    pub name: String,
    /// Matrix convention the client asked for. Applied at the wire boundary only.
    pub row_major: bool,
    pub focus: bool,
    pub subscribed: bool,
}

/// Lifecycle and focus for one WebSocket connection.
#[derive(Debug)]
pub struct ObjectStore {
    connexions: HashMap<ConnexionId, Vec<InstanceId>>,
    controllers: HashMap<InstanceId, Controller>,
    focused: Option<InstanceId>,
    rng: u64,
}

impl ObjectStore {
    pub fn new(seed: u64) -> Self {
        Self {
            connexions: HashMap::new(),
            controllers: HashMap::new(),
            focused: None,
            // A zero seed would stick the generator at zero forever.
            rng: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    /// xorshift64*. Not cryptographic — ids only need to be unique and untidy.
    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    pub fn create_connexion(&mut self) -> ConnexionId {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        loop {
            let mut s = String::with_capacity(16);
            for _ in 0..16 {
                let r = self.next_rand();
                s.push(ALPHABET[(r % ALPHABET.len() as u64) as usize] as char);
            }
            let id = ConnexionId(s);
            if !self.connexions.contains_key(&id) {
                self.connexions.insert(id.clone(), Vec::new());
                return id;
            }
        }
    }

    pub fn create_controller(
        &mut self,
        connexion: &ConnexionId,
        name: &str,
        row_major: bool,
    ) -> Result<InstanceId> {
        if !self.connexions.contains_key(connexion) {
            return Err(Error::Protocol(format!(
                "no such connexion: {}",
                connexion.as_str()
            )));
        }
        let id = loop {
            // Keep it inside u32 and non-zero, like the observed 3050919113.
            let candidate = InstanceId((self.next_rand() as u32) | 1);
            if !self.controllers.contains_key(&candidate) {
                break candidate;
            }
        };
        self.controllers.insert(
            id,
            Controller {
                connexion: connexion.clone(),
                name: name.to_string(),
                row_major,
                focus: false,
                subscribed: false,
            },
        );
        self.connexions
            .get_mut(connexion)
            .expect("checked above")
            .push(id);
        Ok(id)
    }

    pub fn controller(&self, id: InstanceId) -> Option<&Controller> {
        self.controllers.get(&id)
    }

    /// Focus is exclusive: granting it to one controller takes it from any other.
    /// That is what decides which client receives motion.
    pub fn set_focus(&mut self, id: InstanceId, focus: bool) -> Result<()> {
        if !self.controllers.contains_key(&id) {
            return Err(Error::Protocol(format!("no such controller: {}", id.get())));
        }
        if focus {
            for (other, c) in self.controllers.iter_mut() {
                c.focus = *other == id;
            }
            self.focused = Some(id);
        } else {
            if let Some(c) = self.controllers.get_mut(&id) {
                c.focus = false;
            }
            if self.focused == Some(id) {
                self.focused = None;
            }
        }
        Ok(())
    }

    pub fn focused(&self) -> Option<InstanceId> {
        self.focused
    }

    pub fn subscribe(&mut self, topic: &str) -> Result<()> {
        let id = Self::parse_instance_topic(topic)
            .ok_or_else(|| Error::Protocol(format!("not a controller topic: {topic}")))?;
        let c = self
            .controllers
            .get_mut(&id)
            .ok_or_else(|| Error::Protocol(format!("no such controller: {}", id.get())))?;
        c.subscribed = true;
        Ok(())
    }

    pub fn delete_connexion(&mut self, connexion: &ConnexionId) -> Result<()> {
        let ids = self.connexions.remove(connexion).ok_or_else(|| {
            Error::Protocol(format!("no such connexion: {}", connexion.as_str()))
        })?;
        for id in ids {
            self.controllers.remove(&id);
            if self.focused == Some(id) {
                self.focused = None;
            }
        }
        Ok(())
    }

    /// `3dconnexion:3dcontroller/<n>` -> `InstanceId`.
    pub fn parse_instance_topic(topic: &str) -> Option<InstanceId> {
        topic
            .strip_prefix("3dconnexion:3dcontroller/")
            .and_then(|n| n.parse::<u32>().ok())
            .map(InstanceId)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn store() -> ObjectStore {
        ObjectStore::new(42)
    }

    #[test]
    fn a_connexion_is_a_json_string_and_an_instance_is_a_json_integer() {
        let mut s = store();
        let c = s.create_connexion();
        assert!(matches!(c.to_value(), Value::String(_)));
        let i = s.create_controller(&c, "probe", false).unwrap();
        assert!(i.to_value().is_i64() || i.to_value().is_u64());
        assert!(!i.to_value().is_string(), "instance must not be quoted");
    }

    #[test]
    fn a_controller_needs_a_live_connexion() {
        let mut s = store();
        let bogus = ConnexionId::from_raw("nope".into());
        assert!(s.create_controller(&bogus, "probe", false).is_err());
    }

    #[test]
    fn the_topic_is_instance_scoped_and_parses_back() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "probe", false).unwrap();
        let topic = i.topic();
        assert!(topic.starts_with("3dconnexion:3dcontroller/"));
        assert_eq!(ObjectStore::parse_instance_topic(&topic), Some(i));
        assert_eq!(ObjectStore::parse_instance_topic("3dconnexion:3dmouse"), None);
        assert_eq!(ObjectStore::parse_instance_topic("3dconnexion:3dcontroller/x"), None);
    }

    #[test]
    fn row_major_order_is_recorded_per_controller() {
        let mut s = store();
        let c = s.create_connexion();
        let a = s.create_controller(&c, "col", false).unwrap();
        let b = s.create_controller(&c, "row", true).unwrap();
        assert!(!s.controller(a).unwrap().row_major);
        assert!(s.controller(b).unwrap().row_major);
    }

    #[test]
    fn focus_is_exclusive_across_controllers() {
        let mut s = store();
        let c = s.create_connexion();
        let a = s.create_controller(&c, "a", false).unwrap();
        let b = s.create_controller(&c, "b", false).unwrap();

        s.set_focus(a, true).unwrap();
        assert_eq!(s.focused(), Some(a));

        s.set_focus(b, true).unwrap();
        assert_eq!(s.focused(), Some(b), "focus did not move");
        assert!(!s.controller(a).unwrap().focus, "a kept focus");

        s.set_focus(b, false).unwrap();
        assert_eq!(s.focused(), None);
    }

    #[test]
    fn subscribing_marks_the_controller() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "a", false).unwrap();
        assert!(!s.controller(i).unwrap().subscribed);
        s.subscribe(&i.topic()).unwrap();
        assert!(s.controller(i).unwrap().subscribed);
        assert!(s.subscribe("3dconnexion:3dcontroller/999999").is_err());
    }

    #[test]
    fn deleting_a_connexion_releases_its_controllers_and_clears_focus() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "a", false).unwrap();
        s.set_focus(i, true).unwrap();

        s.delete_connexion(&c).unwrap();
        assert!(s.controller(i).is_none(), "controller outlived its connexion");
        assert_eq!(s.focused(), None, "focus outlived its controller");
        assert!(s.delete_connexion(&c).is_err(), "double delete should fail");
    }

    #[test]
    fn ids_are_unique() {
        let mut s = store();
        let c = s.create_connexion();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..500 {
            assert!(seen.insert(s.create_controller(&c, "x", false).unwrap()));
        }
        let mut conns = std::collections::HashSet::new();
        for _ in 0..500 {
            assert!(conns.insert(s.create_connexion()));
        }
    }
}
