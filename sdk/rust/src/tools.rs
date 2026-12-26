use serde_json::{json, Value};
use upap_proto::Capabilities;

/// Thin AI binding: turn a capability list into tool descriptors.
/// This is not the official MCP binding, which remains out of scope for v1.
pub fn capability_tools(capabilities: &Capabilities) -> Vec<Value> {
    let mut tools = vec![
        json!({
            "name": "upap.capabilities",
            "description": "Return the puppet capability list, including action semantics, derive rules, localMotion, and streamAck.",
            "parameters": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "upap.state",
            "description": "Read the current speech, speechFlags, action, tracks, channels, and owners.",
            "parameters": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "upap.interrupt",
            "description": "Stop actions, tracks, speech, backchannel, or everything. scope=backchannel keeps mouth drive.",
            "parameters": {
                "type": "object",
                "properties": {
                    "scope": { "enum": ["all", "actions", "tracks", "speech", "backchannel"] }
                }
            }
        }),
    ];

    if !capabilities.actions.is_empty() {
        let actions: Vec<&str> = capabilities
            .actions
            .iter()
            .map(|action| action.id.as_str())
            .collect();
        let catalog: Vec<Value> = capabilities
            .actions
            .iter()
            .map(|action| {
                json!({
                    "id": action.id,
                    "title": action.title,
                    "description": action.description,
                    "aliases": action.aliases,
                    "intent": action.intent,
                    "interruptible": action.interruptible
                })
            })
            .collect();
        tools.push(json!({
            "name": "upap.play",
            "description": "Play a declared action or expression. Read capabilities.actions for the meaning of each id. After puppet.changed, read capabilities again.",
            "catalog": catalog,
            "parameters": {
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": { "enum": actions },
                    "interrupt": { "type": "boolean" }
                }
            }
        }));
    }

    if !capabilities.channels.is_empty() {
        let channels: Vec<&str> = capabilities
            .channels
            .iter()
            .map(|channel| channel.id.as_str())
            .collect();
        let catalog: Vec<Value> = capabilities
            .channels
            .iter()
            .map(|channel| {
                json!({
                    "id": channel.id,
                    "description": channel.description,
                    "min": channel.min,
                    "max": channel.max,
                    "unit": channel.unit
                })
            })
            .collect();
        tools.push(json!({
            "name": "upap.set",
            "description": "Hold declared continuous channels. Do not sample every frame. Local idle motion listed in localMotion is owned by the puppet.",
            "catalog": catalog,
            "localMotion": capabilities.local_motion,
            "parameters": {
                "type": "object",
                "required": ["values"],
                "properties": {
                    "values": {
                        "type": "object",
                        "propertyNames": { "enum": channels }
                    }
                }
            }
        }));
        if capabilities.derive.allowed {
            tools.push(json!({
                "name": "upap.track",
                "description": "Submit a derived timeline on declared channels allowed by derive.",
                "derive": capabilities.derive,
                "parameters": {
                    "type": "object",
                    "required": ["trackId", "keys"],
                    "properties": {
                        "trackId": { "type": "string" },
                        "keys": { "type": "array" }
                    }
                }
            }));
        }
        if capabilities.has_profile("stream") {
            tools.push(json!({
                "name": "upap.stream",
                "description": "Send a realtime channel sample. Include seq and clockMs. If streamAck is none, do not wait for a per-frame ok.",
                "streamAck": capabilities.stream_ack,
                "parameters": {
                    "type": "object",
                    "required": ["values"],
                    "properties": {
                        "values": {
                            "type": "object",
                            "propertyNames": { "enum": channels }
                        },
                        "seq": { "type": "integer", "minimum": 0 },
                        "clockMs": { "type": "integer", "minimum": 0 }
                    }
                }
            }));
        }
    }

    if !capabilities.speech.states.is_empty() {
        tools.push(json!({
            "name": "upap.speak",
            "description": "Set speech flags and optional mouth samples. Listening and speaking may overlap. Audio stays in the host.",
            "parameters": {
                "type": "object",
                "properties": {
                    "state": { "enum": capabilities.speech.states },
                    "listening": { "type": "boolean" },
                    "thinking": { "type": "boolean" },
                    "speaking": { "type": "boolean" },
                    "backchannel": { "type": "boolean" },
                    "mouthOpen": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "mouthForm": { "type": "number", "minimum": -1.0, "maximum": 1.0 }
                }
            }
        }));
    }

    tools
}
