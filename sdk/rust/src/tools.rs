use serde_json::{json, Value};
use upap_proto::Capabilities;

/// Thin AI binding: turn a capability list into tool descriptors.
/// This is not the official MCP binding, which remains out of scope for v1.
pub fn capability_tools(capabilities: &Capabilities) -> Vec<Value> {
    let mut tools = vec![
        json!({
            "name": "upap.capabilities",
            "description": "Return the puppet capability list.",
            "parameters": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "upap.state",
            "description": "Read the current speech, action, tracks, channels, and owners.",
            "parameters": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "upap.interrupt",
            "description": "Stop actions, tracks, speech, or everything.",
            "parameters": {
                "type": "object",
                "properties": {
                    "scope": { "enum": ["all", "actions", "tracks", "speech"] }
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
        tools.push(json!({
            "name": "upap.play",
            "description": "Play a declared action or expression.",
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
        tools.push(json!({
            "name": "upap.set",
            "description": "Hold declared continuous channels. Do not sample every frame.",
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
        tools.push(json!({
            "name": "upap.track",
            "description": "Submit a derived timeline on declared channels.",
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

    if !capabilities.speech.states.is_empty() {
        tools.push(json!({
            "name": "upap.speak",
            "description": "Set speech state and optional mouth samples. Audio stays in the host.",
            "parameters": {
                "type": "object",
                "required": ["state"],
                "properties": {
                    "state": { "enum": capabilities.speech.states },
                    "mouthOpen": { "type": "number", "minimum": 0.0, "maximum": 1.0 },
                    "mouthForm": { "type": "number", "minimum": -1.0, "maximum": 1.0 }
                }
            }
        }));
    }

    tools
}
