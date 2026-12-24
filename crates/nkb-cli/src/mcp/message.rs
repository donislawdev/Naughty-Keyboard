//! One message of the Model Context Protocol: JSON-RPC 2.0, in the two generations
//! of it an app may speak.
//!
//! - Modern (2026-07-28): no handshake. Every request carries the version it speaks
//!   in `params._meta` and is answered on its own.
//! - Legacy (2025-11-25, 2025-06-18): an `initialize` request agrees on a version,
//!   and it holds until the process ends.
//!
//! A request with the modern metadata is served by the modern rules whatever came
//! before it. Every version and every error code of this server is in this file.
//!
//! The official Rust library is not used: it brings an asynchronous runtime into a
//! program that has none (measured 2026-12-23, `rmcp` 3.17.0).

use crate::json::Json;
use crate::json::read::{Members, Value, member, read};
use nkb_core::text::shown_prose;

/// The versions this server speaks, the newest first. An `initialize` that asks for
/// one it does not know is answered with the newest legacy one.
const MODERN: [&str; 1] = ["2026-07-28"];
const LEGACY: [&str; 2] = ["2025-11-25", "2025-06-18"];

/// The version whose schema wants `"id": null` on an error about a message whose id
/// could not be read. Every later one leaves the id out.
const NULL_ID: &str = "2025-06-18";

/// The keys of `params._meta`.
const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const META_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
const META_CLIENT: &str = "io.modelcontextprotocol/clientInfo";
const META_SERVER: &str = "io.modelcontextprotocol/serverInfo";

/// How long an app may keep a list, in milliseconds. No list changes while the
/// process runs, so this bounds only how long an app that keeps them across restarts
/// shows an old one after an update.
const KEEPS: i64 = 5 * 60 * 1000;

/// The members of a result, in the order they are sent.
pub(super) type Named = Vec<(&'static str, Json)>;

/// How much of a name from the other side an answer or a log line repeats.
pub(super) const REPEATED: usize = 60;

/// The error codes: those of JSON-RPC, the one MCP adds, and one of ours outside the
/// range the specification keeps for itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub(super) enum Code {
    Parse = -32700,
    InvalidRequest = -32600,
    UnknownMethod = -32601,
    InvalidParams = -32602,
    Internal = -32603,
    UnsupportedVersion = -32022,
    Busy = -31001,
}

/// An error of the protocol: the app did something wrong, not the model. What a model
/// can put right is an answer of the tool instead (`connection.rs`).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Refusal {
    pub(super) code: Code,
    pub(super) message: String,
    data: Option<Json>,
}

impl Refusal {
    pub(super) fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            data: None,
        }
    }

    /// The error as the line that is sent. `version` decides what stands for an id
    /// that could not be read.
    pub(super) fn sent(self, to: Option<&Id>, version: Option<&str>) -> String {
        let mut error = vec![
            ("code", Json::Number(i64::from(self.code as i32))),
            ("message", Json::Text(self.message)),
        ];
        error.extend(self.data.map(|data| ("data", data)));
        let mut members = vec![("jsonrpc", Json::text("2.0"))];
        match to {
            Some(id) => members.push(("id", id.to_json())),
            None if version == Some(NULL_ID) => members.push(("id", Json::Null)),
            None => {}
        }
        members.push(("error", Json::object(error)));
        as_line(&Json::object(members))
    }
}

/// A result as the line that is sent.
pub(super) fn answered(to: &Id, result: Named) -> String {
    as_line(&Json::object([
        ("jsonrpc", Json::text("2.0")),
        ("id", to.to_json()),
        ("result", Json::object(result)),
    ]))
}

/// A message the way it is sent. In ASCII alone: every other character goes out as an
/// escape, so a message is one line to every reader and no code page can change it on
/// the way.
fn as_line(message: &Json) -> String {
    message.on_one_line(|character| !character.is_ascii())
}

/// The id of a request, which its answer carries back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Id {
    Text(String),
    Number(i64),
}

impl Id {
    /// Nothing for a value that is no id: null, a fraction, a list.
    fn of(value: &Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(Self::Text(text.clone())),
            Value::Number(number) => number.parse().ok().map(Self::Number),
            _ => None,
        }
    }

    fn to_json(&self) -> Json {
        match self {
            Self::Text(text) => Json::text(text),
            Self::Number(number) => Json::Number(*number),
        }
    }
}

/// One message that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Message {
    /// `None` for a message nobody waits for an answer to: a notification, or an
    /// answer to a request this server never sent.
    pub(super) id: Option<Id>,
    pub(super) method: String,
    pub(super) params: Members,
}

/// Why a line is no message, and the id when it could still be read, so the answer
/// reaches the request it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Unread {
    pub(super) id: Option<Id>,
    pub(super) refusal: Refusal,
}

/// Reads one line.
pub(super) fn decode(line: &[u8]) -> Result<Message, Unread> {
    let refused = |id: Option<Id>, code, message: &str| {
        Err(Unread {
            id,
            refusal: Refusal::new(code, message),
        })
    };
    let members = match read(line) {
        Ok(Value::Object(members)) => members,
        Ok(Value::Array(_)) => {
            return refused(
                None,
                Code::InvalidRequest,
                "a list of messages is not part of MCP: send one message per line",
            );
        }
        Ok(_) => {
            return refused(
                None,
                Code::InvalidRequest,
                "a message must be a JSON object",
            );
        }
        Err(why) => {
            return refused(None, Code::Parse, &format!("not a JSON message: {why}"));
        }
    };
    let given = member(&members, "id");
    let id = given.and_then(Id::of);
    if member(&members, "jsonrpc").and_then(Value::as_text) != Some("2.0") {
        return refused(
            id,
            Code::InvalidRequest,
            "a message must carry \"jsonrpc\": \"2.0\"",
        );
    }
    let method = match member(&members, "method") {
        Some(Value::Text(method)) => method.clone(),
        Some(_) => return refused(id, Code::InvalidRequest, "the method must be a string"),
        None if ["result", "error"]
            .iter()
            .any(|name| member(&members, name).is_some()) =>
        {
            return Ok(Message {
                id: None,
                method: String::new(),
                params: Members::new(),
            });
        }
        None => return refused(id, Code::InvalidRequest, "a message must carry a method"),
    };
    if given.is_some() && id.is_none() {
        return refused(
            None,
            Code::InvalidRequest,
            "a request id must be a string or a whole number, never null",
        );
    }
    let params = members.into_iter().find(|(name, _)| name == "params");
    let params = match params.map(|(_, params)| params) {
        None => Members::new(),
        Some(Value::Object(params)) => params,
        // JSON-RPC answers no notification, not even one it cannot read.
        Some(_) if id.is_none() => Members::new(),
        Some(_) => return refused(id, Code::InvalidParams, "params must be a JSON object"),
    };
    Ok(Message { id, method, params })
}

/// `params._meta`, when there is an object there.
fn meta(params: &Members) -> Option<&Members> {
    member(params, "_meta").and_then(Value::as_object)
}

/// Whether a request says itself which version it speaks.
pub(super) fn speaks_for_itself(params: &Members) -> bool {
    meta(params).is_some_and(|meta| member(meta, META_VERSION).is_some())
}

/// The version of a modern request, once the metadata the specification requires is
/// found in it. A request that is neither `initialize` nor modern comes here as well,
/// so its answer says what was missing.
pub(super) fn modern_version(params: &Members) -> Result<&'static str, Refusal> {
    let missing = |message: String| Refusal::new(Code::InvalidParams, message);
    let Some(meta) = meta(params) else {
        return Err(missing(format!(
            "params._meta is missing: a request must carry {META_VERSION} and {META_CAPABILITIES}, or the connection must open with initialize"
        )));
    };
    let Some(asked) = member(meta, META_VERSION).and_then(Value::as_text) else {
        return Err(missing(format!(
            "params._meta must carry {META_VERSION} as a string"
        )));
    };
    let Some(version) = MODERN.into_iter().find(|&known| known == asked) else {
        return Err(Refusal {
            code: Code::UnsupportedVersion,
            message: "this protocol version is not supported: retry with one of the versions in error.data.supported".to_owned(),
            data: Some(Json::object([
                ("supported", supported()),
                ("requested", Json::Text(shown_prose(asked, REPEATED))),
            ])),
        });
    };
    if member(meta, META_CAPABILITIES)
        .and_then(Value::as_object)
        .is_none()
    {
        return Err(missing(format!(
            "params._meta must carry {META_CAPABILITIES} as an object"
        )));
    }
    Ok(version)
}

/// The version `initialize` settles on: the one the app asked for, or our newest.
pub(super) fn legacy_version(params: &Members) -> Result<&'static str, Refusal> {
    let Some(asked) = member(params, "protocolVersion").and_then(Value::as_text) else {
        return Err(Refusal::new(
            Code::InvalidParams,
            "initialize must carry protocolVersion as a string",
        ));
    };
    Ok(LEGACY
        .into_iter()
        .find(|&known| known == asked)
        .unwrap_or(LEGACY[0]))
}

/// Every version there is, for an app to choose from.
pub(super) fn supported() -> Json {
    Json::Array(MODERN.into_iter().chain(LEGACY).map(Json::text).collect())
}

/// What the app says it is, wherever its version puts that.
pub(super) fn client(params: &Members) -> Option<String> {
    let info = member(params, "clientInfo")
        .or_else(|| member(meta(params)?, META_CLIENT))?
        .as_object()?;
    let said = |name| member(info, name).and_then(Value::as_text);
    let name = [said("name"), said("version")]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    Some(shown_prose(&name, REPEATED))
}

/// What this server says it is.
pub(super) fn server_info() -> Json {
    Json::object([
        ("name", Json::text("naughty-keyboard")),
        ("title", Json::text("Naughty Keyboard")),
        ("version", Json::text(crate::VERSION)),
    ])
}

/// A result as its version wants it. A modern one names its kind and the server it
/// came from, and one that `keeps` says for how long. A legacy one goes out as it is,
/// since those versions define none of these.
pub(super) fn complete(mut result: Named, version: &str, keeps: bool) -> Named {
    if MODERN.contains(&version) {
        result.push(("resultType", Json::text("complete")));
        if keeps {
            result.push(("ttlMs", Json::Number(KEEPS)));
            result.push(("cacheScope", Json::text("private")));
        }
        result.push(("_meta", Json::object([(META_SERVER, server_info())])));
    }
    result
}
