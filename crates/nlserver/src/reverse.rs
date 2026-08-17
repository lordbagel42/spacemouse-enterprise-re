use crate::objects::InstanceId;
use crate::wamp::Message;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio::sync::oneshot;

/// Build the inner CALL array for a `self:read`.
///
/// Index 3 is the empty string in every frame observed from the real server. It is
/// emitted rather than omitted because the client indexes positionally.
pub fn read_call(call_id: &str, prop: &str) -> Value {
    json!([2, call_id, "self:read", "", prop])
}

/// Build the inner CALL array for a `self:update`. The value sits at index 5.
pub fn update_call(call_id: &str, prop: &str, value: Value) -> Value {
    json!([2, call_id, "self:update", "", prop, value])
}

/// Wrap a tunnelled call in the EVENT that carries it to the client.
pub fn event_for(instance: InstanceId, inner: Value) -> Message {
    Message::Event {
        topic: instance.topic(),
        payload: inner,
    }
}

/// Matches `CALLRESULT` frames arriving on the main socket back to the tunnelled
/// call that asked for them.
///
/// Dropping a `Correlator` drops every pending sender, which makes every waiting
/// receiver error rather than hang. That is deliberate: a session teardown must never
/// leave a task blocked on a reply that can no longer arrive.
#[derive(Debug, Default)]
pub struct Correlator {
    pending: HashMap<String, oneshot::Sender<Value>>,
    counter: u64,
}

impl Correlator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserve a call id and return the receiver its reply will arrive on.
    pub fn issue(&mut self) -> (String, oneshot::Receiver<Value>) {
        self.counter = self.counter.wrapping_add(1);
        let id = format!("s{:016x}", self.counter);
        let (tx, rx) = oneshot::channel();
        self.pending.insert(id.clone(), tx);
        (id, rx)
    }

    /// Deliver a reply. Returns false if the id was unknown — which happens
    /// legitimately after a timeout, so it is reported rather than treated as fatal.
    pub fn resolve(&mut self, call_id: &str, value: Value) -> bool {
        match self.pending.remove(call_id) {
            Some(tx) => {
                let _ = tx.send(value);
                true
            }
            None => false,
        }
    }

    /// Abandon a call, releasing its waiter with an error.
    pub fn fail(&mut self, call_id: &str) -> bool {
        self.pending.remove(call_id).is_some()
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_read_call_matches_the_observed_shape() {
        let v = read_call("uT8n196oDhJJuJPG", "view.affine");
        assert_eq!(v, json!([2, "uT8n196oDhJJuJPG", "self:read", "", "view.affine"]));
        assert_eq!(v[3], json!(""), "index 3 must be the empty string");
        assert_eq!(v.as_array().unwrap().len(), 5, "a read has no value element");
    }

    #[test]
    fn an_update_call_carries_the_value_at_index_five() {
        let v = update_call("abc", "hit.selectionOnly", json!(false));
        assert_eq!(
            v,
            json!([2, "abc", "self:update", "", "hit.selectionOnly", false])
        );
        assert_eq!(v[3], json!(""));
        assert_eq!(v[5], json!(false));
    }

    #[test]
    fn the_event_wrapper_targets_the_instance_topic() {
        let inst = InstanceId::from_raw(3050919113);
        let inner = read_call("c9", "model.extents");
        match event_for(inst, inner.clone()) {
            Message::Event { topic, payload } => {
                assert_eq!(topic, "3dconnexion:3dcontroller/3050919113");
                assert_eq!(payload, inner);
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn issued_call_ids_are_unique() {
        let mut c = Correlator::new();
        let mut seen = std::collections::HashSet::new();
        let mut keep = Vec::new();
        for _ in 0..500 {
            let (id, rx) = c.issue();
            assert!(seen.insert(id), "duplicate call id");
            keep.push(rx);
        }
        assert_eq!(c.pending(), 500);
    }

    #[test]
    fn resolving_delivers_the_value_to_the_waiter() {
        let mut c = Correlator::new();
        let (id, mut rx) = c.issue();
        assert!(c.resolve(&id, json!({"ok": true})));
        assert_eq!(rx.try_recv().unwrap(), json!({"ok": true}));
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn resolving_an_unknown_call_id_is_reported_not_fatal() {
        let mut c = Correlator::new();
        assert!(!c.resolve("never-issued", json!(1)));
    }

    #[test]
    fn failing_a_call_drops_the_waiter_so_it_does_not_hang() {
        let mut c = Correlator::new();
        let (id, mut rx) = c.issue();
        assert!(c.fail(&id));
        // The sender was dropped without sending: the receiver must error, not block.
        assert!(rx.try_recv().is_err());
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn dropping_the_correlator_releases_every_waiter() {
        let mut c = Correlator::new();
        let (_id, mut rx) = c.issue();
        drop(c);
        assert!(rx.try_recv().is_err(), "waiter would have hung forever");
    }
}
