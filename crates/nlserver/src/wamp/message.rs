use crate::error::{Error, Result};
use serde_json::{json, Value};

/// The WAMP v1 message types this server uses. Numbers are the wire type ids.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `[0, sessionId, protocolVersion, serverIdent]` — the server speaks first.
    Welcome {
        session_id: String,
        protocol: u8,
        ident: String,
    },
    /// `[1, prefix, uri]`
    Prefix { prefix: String, uri: String },
    /// `[2, callId, procUri, ...args]`
    Call {
        call_id: String,
        proc_uri: String,
        args: Vec<Value>,
    },
    /// `[3, callId, result]`
    CallResult { call_id: String, result: Value },
    /// `[4, callId, errorUri, errorDesc]`
    CallError {
        call_id: String,
        error_uri: String,
        desc: String,
    },
    /// `[5, topicUri]`
    Subscribe { topic: String },
    /// `[8, topicUri, payload]`
    Event { topic: String, payload: Value },
}

fn str_at(a: &[Value], i: usize) -> Result<String> {
    a.get(i)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| Error::Protocol(format!("expected a string at index {i}")))
}

impl Message {
    pub fn encode(&self) -> Value {
        match self {
            Message::Welcome {
                session_id,
                protocol,
                ident,
            } => json!([0, session_id, protocol, ident]),
            Message::Prefix { prefix, uri } => json!([1, prefix, uri]),
            Message::Call {
                call_id,
                proc_uri,
                args,
            } => {
                let mut v = vec![json!(2), json!(call_id), json!(proc_uri)];
                v.extend(args.iter().cloned());
                Value::Array(v)
            }
            Message::CallResult { call_id, result } => json!([3, call_id, result]),
            Message::CallError {
                call_id,
                error_uri,
                desc,
            } => json!([4, call_id, error_uri, desc]),
            Message::Subscribe { topic } => json!([5, topic]),
            Message::Event { topic, payload } => json!([8, topic, payload]),
        }
    }

    pub fn decode(v: &Value) -> Result<Message> {
        let a = v
            .as_array()
            .ok_or_else(|| Error::Protocol("frame is not an array".into()))?;
        let ty = a
            .first()
            .and_then(|t| t.as_u64())
            .ok_or_else(|| Error::Protocol("frame has no message type".into()))?;
        match ty {
            0 => Ok(Message::Welcome {
                session_id: str_at(a, 1)?,
                protocol: a.get(2).and_then(|p| p.as_u64()).unwrap_or(1) as u8,
                ident: str_at(a, 3)?,
            }),
            1 => Ok(Message::Prefix {
                prefix: str_at(a, 1)?,
                uri: str_at(a, 2)?,
            }),
            2 => Ok(Message::Call {
                call_id: str_at(a, 1)?,
                proc_uri: str_at(a, 2)?,
                args: a.iter().skip(3).cloned().collect(),
            }),
            3 => Ok(Message::CallResult {
                call_id: str_at(a, 1)?,
                result: a.get(2).cloned().unwrap_or(Value::Null),
            }),
            4 => Ok(Message::CallError {
                call_id: str_at(a, 1)?,
                error_uri: str_at(a, 2)?,
                desc: str_at(a, 3)?,
            }),
            5 => Ok(Message::Subscribe {
                topic: str_at(a, 1)?,
            }),
            8 => Ok(Message::Event {
                topic: str_at(a, 1)?,
                payload: a.get(2).cloned().unwrap_or(Value::Null),
            }),
            other => Err(Error::Protocol(format!("unknown message type {other}"))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn welcome_matches_the_observed_frame() {
        let m = Message::Welcome {
            session_id: "bS5p2X8gs7B4Bv5f".into(),
            protocol: 1,
            ident: "Nl-Proxy v1.5.0.21893".into(),
        };
        assert_eq!(
            m.encode(),
            json!([0, "bS5p2X8gs7B4Bv5f", 1, "Nl-Proxy v1.5.0.21893"])
        );
    }

    #[test]
    fn decodes_the_three_real_prefix_frames() {
        for (p, u) in [
            ("3dx_rpc", "wss://127.51.68.120/3dconnexion#"),
            ("3dconnexion", "wss://127.51.68.120/3dconnexion"),
            ("self", "https://cad.onshape.com/documents/d/w/e"),
        ] {
            let v = json!([1, p, u]);
            match Message::decode(&v).unwrap() {
                Message::Prefix { prefix, uri } => {
                    assert_eq!(prefix, p);
                    assert_eq!(uri, u);
                }
                other => panic!("wrong variant: {other:?}"),
            }
        }
    }

    #[test]
    fn decodes_the_create_3dmouse_call_with_a_bare_version_string() {
        let v = json!([2, "c1", "3dx_rpc:create", "3dconnexion:3dmouse", "1.0"]);
        match Message::decode(&v).unwrap() {
            Message::Call { call_id, proc_uri, args } => {
                assert_eq!(call_id, "c1");
                assert_eq!(proc_uri, "3dx_rpc:create");
                assert_eq!(args, vec![json!("3dconnexion:3dmouse"), json!("1.0")]);
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn decodes_the_create_3dcontroller_call_with_an_options_object() {
        let v = json!([2, "c2", "3dx_rpc:create", "3dconnexion:3dcontroller",
                       "q4DZOztF3vkeiEEa",
                       {"version": 1.0, "name": "probe", "rowMajorOrder": false}]);
        match Message::decode(&v).unwrap() {
            Message::Call { args, .. } => {
                assert_eq!(args.len(), 3);
                assert_eq!(args[2]["rowMajorOrder"], json!(false));
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn call_result_round_trips() {
        let m = Message::CallResult {
            call_id: "c2".into(),
            result: json!({"instance": 3050919113u32}),
        };
        let back = Message::decode(&m.encode()).unwrap();
        assert_eq!(back, m);
    }

    #[test]
    fn call_error_matches_the_documented_shape() {
        let m = Message::CallError {
            call_id: "x1".into(),
            error_uri: "self:read#generic".into(),
            desc: "view.bogus unknown property".into(),
        };
        assert_eq!(
            m.encode(),
            json!([4, "x1", "self:read#generic", "view.bogus unknown property"])
        );
    }

    #[test]
    fn subscribe_carries_the_instance_scoped_topic() {
        let v = json!([5, "3dconnexion:3dcontroller/3050919113"]);
        match Message::decode(&v).unwrap() {
            Message::Subscribe { topic } => {
                assert_eq!(topic, "3dconnexion:3dcontroller/3050919113")
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn event_wraps_a_tunnelled_call_verbatim() {
        let inner = json!([2, "uT8n196oDhJJuJPG", "self:update", "", "hit.selectionOnly", false]);
        let m = Message::Event {
            topic: "3dconnexion:3dcontroller/3050919113".into(),
            payload: inner.clone(),
        };
        let encoded = m.encode();
        assert_eq!(encoded[0], json!(8));
        assert_eq!(encoded[2], inner);
    }

    #[test]
    fn a_non_array_frame_is_an_error_not_a_panic() {
        assert!(Message::decode(&json!({"hello": "world"})).is_err());
        assert!(Message::decode(&json!([])).is_err());
        assert!(Message::decode(&json!([99, "x"])).is_err());
        assert!(Message::decode(&json!([2])).is_err());
    }
}
