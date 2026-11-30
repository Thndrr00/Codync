//! The event stream, conversation search and event webhook part of `GET /api/openapi.json`.
//!
//! Kept beside the design and artifact document ([`super::openapi::OPENAPI`]) and merged into
//! it once, so each contract stays a readable JSON file of its own.

use serde_json::Value;
use std::sync::LazyLock;

/// Paths, `OpenAPI` 3.1 `webhooks`, methods and schemas added to the base document.
const EVENTS: &str = r##"{
  "methods": ["searchMessages", "eventWebhooks", "setEventWebhook"],
  "requests": ["SearchMessagesRequest", "SetEventWebhookRequest"],
  "responses": ["SearchMessagesResponse", "EventWebhookStatus"],
  "table": "\n| `searchMessages` | `SearchMessagesRequest` | `SearchMessagesResponse` |\n| `eventWebhooks` | `EmptyRequest` | `EventWebhookStatus` |\n| `setEventWebhook` | `SetEventWebhookRequest` | `EventWebhookStatus` |",
  "paths": {
    "/events": {
      "get": {
        "summary": "Catch-up and live host events",
        "description": "Server-sent events. Each `data:` line is one JSON event with a `type` and, for mutations, a global `rev`. The first event is `hello` (its `rev` is a watermark, not an applied event); then every event after `since` in rev order, then live ones. On `resync` drop local state and reconnect from 0. Upsert by id and never skip an event you can't decode.",
        "parameters": [
          {
            "name": "since",
            "in": "query",
            "required": false,
            "description": "The highest `rev` already applied; 0 for everything.",
            "schema": { "type": "integer", "minimum": 0 }
          }
        ],
        "responses": {
          "200": {
            "description": "An endless `text/event-stream`.",
            "content": { "text/event-stream": { "schema": { "type": "string" } } }
          },
          "401": { "$ref": "#/components/responses/Unauthorized" }
        }
      }
    }
  },
  "webhooks": {
    "hostEvent": {
      "post": {
        "summary": "A host event, as metadata only",
        "description": "Sent to the address saved with `setEventWebhook` for the selected event kinds. The body never carries message text, file paths or credentials: read the entity through the API with its id. `X-Codync-Signature` is `sha256=` and the hex HMAC-SHA256 of the raw body with the signing secret. Delivery is best effort and live only (three attempts, five-second timeout, no redirects); reconcile with `/events?since=<rev>`. Reject an `id` you already processed.",
        "parameters": [
          {
            "name": "X-Codync-Signature",
            "in": "header",
            "required": true,
            "schema": { "type": "string", "pattern": "^sha256=[a-f0-9]{64}$" }
          }
        ],
        "requestBody": {
          "required": true,
          "content": { "application/json": { "schema": { "$ref": "#/components/schemas/WebhookEvent" } } }
        },
        "responses": { "200": { "description": "Any 2xx accepts the event; 4xx other than 408 and 429 stops the retries." } }
      }
    }
  },
  "schemas": {
    "EventKind": { "type": "string", "enum": ["bot", "entry", "artifact"] },
    "WebhookEvent": {
      "type": "object",
      "required": ["version", "id", "event", "at", "rev", "entityId", "botId"],
      "properties": {
        "version": { "const": 1 },
        "id": { "type": "string", "description": "Unique per delivery attempt group; use it to drop duplicates." },
        "event": { "$ref": "#/components/schemas/EventKind" },
        "at": { "type": "integer", "description": "Milliseconds since the Unix epoch." },
        "rev": { "type": "integer" },
        "entityId": { "type": "string" },
        "botId": { "type": ["string", "null"] }
      },
      "additionalProperties": false
    },
    "EventDelivery": {
      "type": "object",
      "required": ["id", "at", "event", "rev", "attempts", "state", "httpStatus"],
      "properties": {
        "id": { "type": "string" },
        "at": { "type": "integer" },
        "event": { "$ref": "#/components/schemas/EventKind" },
        "rev": { "type": "integer" },
        "attempts": { "type": "integer", "minimum": 1, "maximum": 3 },
        "state": { "type": "string", "enum": ["delivered", "failed"] },
        "httpStatus": { "type": ["integer", "null"] }
      },
      "additionalProperties": false
    },
    "EventWebhookStatus": {
      "type": "object",
      "required": ["url", "events", "secret", "lastDelivery"],
      "properties": {
        "url": { "type": ["string", "null"] },
        "events": { "type": "array", "items": { "$ref": "#/components/schemas/EventKind" } },
        "secret": { "type": "boolean", "description": "Whether a signing secret is saved; the secret itself is never returned." },
        "lastDelivery": { "oneOf": [{ "$ref": "#/components/schemas/EventDelivery" }, { "type": "null" }] }
      },
      "additionalProperties": false
    },
    "SetEventWebhookRequest": {
      "type": "object",
      "required": ["url"],
      "description": "An empty `url` removes the webhook and its secret. Only this computer may call it.",
      "properties": {
        "url": { "type": "string", "description": "HTTPS, or plain HTTP on this computer." },
        "events": { "type": "array", "minItems": 1, "items": { "$ref": "#/components/schemas/EventKind" } },
        "secret": { "type": "string", "minLength": 32, "maxLength": 256, "description": "Required the first time; kept in the encrypted vault." }
      },
      "additionalProperties": false
    },
    "SearchMessagesRequest": {
      "type": "object",
      "required": ["query", "botIds"],
      "properties": {
        "query": { "type": "string" },
        "botIds": { "type": "array", "minItems": 1, "items": { "type": "string" } },
        "scope": { "type": "string", "enum": ["all", "main", "threads"] },
        "beforeSeq": { "type": "integer" },
        "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
      },
      "additionalProperties": false
    },
    "SearchMessagesResponse": {
      "type": "object",
      "required": ["results", "next"],
      "properties": {
        "results": {
          "type": "array",
          "items": {
            "type": "object",
            "required": ["id", "botId", "threadId", "seq", "text", "createdAt"],
            "properties": {
              "id": { "type": "string" },
              "botId": { "type": "string" },
              "threadId": { "type": ["string", "null"] },
              "seq": { "type": "integer" },
              "text": { "type": "string", "description": "An excerpt around the first match, including call transcripts." },
              "createdAt": { "type": "integer" }
            },
            "additionalProperties": false
          }
        },
        "next": { "type": ["integer", "null"], "description": "Pass as `beforeSeq` for the next page." }
      },
      "additionalProperties": false
    }
  }
}"##;

/// The full document served at `GET /api/openapi.json`.
pub static DOCUMENT: LazyLock<String> = LazyLock::new(|| merged().to_string());

fn merged() -> Value {
    let mut document: Value =
        serde_json::from_str(super::openapi::OPENAPI).expect("the base OpenAPI document is valid JSON");
    let events: Value = serde_json::from_str(EVENTS).expect("the event OpenAPI fragment is valid JSON");
    let schemas = &mut document["components"]["schemas"];
    extend(&mut schemas["Method"]["enum"], &events["methods"]);
    for (name, schema) in events["schemas"].as_object().into_iter().flatten() {
        schemas[name] = schema.clone();
    }
    for (path, item) in events["paths"].as_object().into_iter().flatten() {
        document["paths"][path] = item.clone();
    }
    document["webhooks"] = events["webhooks"].clone();
    let post = &mut document["paths"]["/api/{method}"]["post"];
    if let (Some(description), Some(rows)) = (post["description"].as_str(), events["table"].as_str()) {
        post["description"] = Value::String(format!("{description}{rows}"));
    }
    let refs = |names: &Value| -> Value {
        names
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|name| serde_json::json!({ "$ref": format!("#/components/schemas/{name}") }))
            .collect()
    };
    extend(&mut post["requestBody"]["content"]["application/json"]["schema"]["oneOf"], &refs(&events["requests"]));
    extend(
        &mut post["responses"]["200"]["content"]["application/json"]["schema"]["oneOf"],
        &refs(&events["responses"]),
    );
    document
}

fn extend(target: &mut Value, items: &Value) {
    if let (Some(target), Some(items)) = (target.as_array_mut(), items.as_array()) {
        target.extend(items.iter().cloned());
    }
}

#[cfg(test)]
mod tests {
    use super::merged;

    #[test]
    fn event_methods_webhooks_and_stream_join_the_base_document() {
        let document = merged();
        let methods = document["components"]["schemas"]["Method"]["enum"].as_array().expect("a method enum");
        for method in ["designSystems", "searchMessages", "eventWebhooks", "setEventWebhook"] {
            assert!(methods.iter().any(|value| value == method), "{method} is documented");
        }
        assert!(document["paths"]["/events"]["get"].is_object());
        assert!(document["paths"]["/api/{method}"]["post"].is_object());
        assert!(document["webhooks"]["hostEvent"]["post"].is_object());
        // Every reference the fragment adds resolves to a schema of the merged document.
        let text = document.to_string();
        for name in text.split("#/components/schemas/").skip(1).filter_map(|rest| rest.split('"').next()) {
            assert!(document["components"]["schemas"][name].is_object(), "{name} is defined");
        }
    }
}
