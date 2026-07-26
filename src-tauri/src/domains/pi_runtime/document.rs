use std::{collections::HashSet, fmt::Write as _, str};

use jsonc_parser::{
    ParseOptions,
    cst::{CstInputValue, CstObject, CstRootNode},
    json,
};
use serde::{
    Deserialize, Deserializer,
    de::{self, MapAccess, SeqAccess, Visitor},
};
use serde_json::{Map, Number, Value};
use sha2::{Digest, Sha256};
use thiserror::Error;

const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];

#[derive(Debug, Error)]
pub enum ConfigDocumentError {
    #[error("configuration is not valid UTF-8")]
    InvalidUtf8(#[source] str::Utf8Error),
    #[error("configuration is not valid strict JSON")]
    InvalidJson(#[source] serde_json::Error),
    #[error("configuration syntax tree could not be built")]
    InvalidSyntaxTree(#[source] jsonc_parser::errors::ParseError),
    #[error("configuration root must be an object")]
    RootNotObject,
    #[error("models providers must be an object")]
    ProvidersNotObject,
    #[error("managed model provider is missing")]
    ProfileMissing,
}

// These flags are independent Pi model capabilities, not one state machine.
#[allow(clippy::struct_excessive_bools)]
pub struct ModelProfileDocumentInput<'a> {
    pub provider: &'a str,
    pub model_id: &'a str,
    pub display_name: &'a str,
    pub base_url: &'a str,
    pub api_kind: &'a str,
    pub api_key_command: &'a str,
    pub auth_header: bool,
    pub reasoning: bool,
    pub images: bool,
    pub max_maps_to_ultra: bool,
    pub context_window: u32,
    pub max_tokens: u32,
}

#[derive(Debug, Clone)]
pub struct ParsedDocument {
    pub value: Value,
    pub revision: String,
}

impl ParsedDocument {
    pub fn parse(bytes: &[u8]) -> Result<Self, ConfigDocumentError> {
        let text = text_without_bom(bytes)?;
        let value = parse_unique_json(text)?;
        if !value.is_object() {
            return Err(ConfigDocumentError::RootNotObject);
        }
        let revision = sha256(bytes);
        Ok(Self { value, revision })
    }
}

pub fn edit_model_defaults(
    bytes: &[u8],
    provider: &str,
    model_id: &str,
) -> Result<Vec<u8>, ConfigDocumentError> {
    edit_string_settings(
        bytes,
        &[("defaultProvider", provider), ("defaultModel", model_id)],
    )
}

pub fn edit_thinking_level(bytes: &[u8], level: &str) -> Result<Vec<u8>, ConfigDocumentError> {
    edit_string_settings(bytes, &[("defaultThinkingLevel", level)])
}

fn edit_string_settings(
    bytes: &[u8],
    values: &[(&str, &str)],
) -> Result<Vec<u8>, ConfigDocumentError> {
    let had_bom = bytes.starts_with(UTF8_BOM);
    let text = text_without_bom(bytes)?;
    let value = parse_unique_json(text)?;
    if !value.is_object() {
        return Err(ConfigDocumentError::RootNotObject);
    }

    let root = CstRootNode::parse(text, &strict_parse_options())
        .map_err(ConfigDocumentError::InvalidSyntaxTree)?;
    let object = root
        .object_value()
        .ok_or(ConfigDocumentError::RootNotObject)?;

    for &(name, value) in values {
        if let Some(property) = object.get(name) {
            property.set_value(json!(value));
        } else {
            object.append(name, json!(value));
        }
    }

    finish_edit(&root, had_bom)
}

pub fn upsert_model_profile(
    bytes: &[u8],
    input: &ModelProfileDocumentInput<'_>,
    updating: bool,
) -> Result<Vec<u8>, ConfigDocumentError> {
    let had_bom = bytes.starts_with(UTF8_BOM);
    let text = text_without_bom(bytes)?;
    let value = parse_unique_json(text)?;
    if !value.is_object() {
        return Err(ConfigDocumentError::RootNotObject);
    }

    let root = CstRootNode::parse(text, &strict_parse_options())
        .map_err(ConfigDocumentError::InvalidSyntaxTree)?;
    let object = root
        .object_value()
        .ok_or(ConfigDocumentError::RootNotObject)?;
    let providers = match object.get("providers") {
        Some(property) => property
            .object_value()
            .ok_or(ConfigDocumentError::ProvidersNotObject)?,
        None => object
            .object_value_or_create("providers")
            .ok_or(ConfigDocumentError::ProvidersNotObject)?,
    };

    if updating {
        let provider = providers
            .object_value(input.provider)
            .ok_or(ConfigDocumentError::ProfileMissing)?;
        update_provider(&provider, input)?;
    } else {
        providers.append(input.provider, profile_input_value(input));
    }

    finish_edit(&root, had_bom)
}

pub fn delete_model_profile(bytes: &[u8], provider: &str) -> Result<Vec<u8>, ConfigDocumentError> {
    let had_bom = bytes.starts_with(UTF8_BOM);
    let text = text_without_bom(bytes)?;
    let value = parse_unique_json(text)?;
    if !value.is_object() {
        return Err(ConfigDocumentError::RootNotObject);
    }

    let root = CstRootNode::parse(text, &strict_parse_options())
        .map_err(ConfigDocumentError::InvalidSyntaxTree)?;
    let object = root
        .object_value()
        .ok_or(ConfigDocumentError::RootNotObject)?;
    let providers = object
        .object_value("providers")
        .ok_or(ConfigDocumentError::ProvidersNotObject)?;
    providers
        .get(provider)
        .ok_or(ConfigDocumentError::ProfileMissing)?
        .remove();

    finish_edit(&root, had_bom)
}

fn update_provider(
    provider: &CstObject,
    input: &ModelProfileDocumentInput<'_>,
) -> Result<(), ConfigDocumentError> {
    set_property(provider, "baseUrl", input.base_url.into());
    set_property(provider, "api", input.api_kind.into());
    set_property(provider, "apiKey", input.api_key_command.into());
    set_property(provider, "authHeader", input.auth_header.into());

    let models = provider
        .array_value("models")
        .ok_or(ConfigDocumentError::ProfileMissing)?;
    let model = models
        .elements()
        .into_iter()
        .filter_map(|element| element.as_object())
        .find(|model| {
            model
                .get("id")
                .and_then(|property| property.to_serde_value())
                .and_then(|value| value.as_str().map(str::to_owned))
                .as_deref()
                == Some(input.model_id)
        })
        .ok_or(ConfigDocumentError::ProfileMissing)?;
    update_model(&model, input);
    Ok(())
}

fn update_model(model: &CstObject, input: &ModelProfileDocumentInput<'_>) {
    set_property(model, "name", input.display_name.into());
    set_property(model, "reasoning", input.reasoning.into());
    set_max_thinking_effort(model, input.max_maps_to_ultra);
    set_property(
        model,
        "input",
        if input.images {
            CstInputValue::Array(vec!["text".into(), "image".into()])
        } else {
            CstInputValue::Array(vec!["text".into()])
        },
    );
    set_property(model, "contextWindow", input.context_window.into());
    set_property(model, "maxTokens", input.max_tokens.into());
}

fn set_max_thinking_effort(model: &CstObject, maps_to_ultra: bool) {
    let effort = if maps_to_ultra { "ultra" } else { "max" };
    if let Some(map) = model.object_value("thinkingLevelMap") {
        set_property(&map, "max", effort.into());
    } else {
        set_property(
            model,
            "thinkingLevelMap",
            CstInputValue::Object(vec![("max".to_owned(), effort.into())]),
        );
    }
}

fn set_property(object: &CstObject, name: &str, value: CstInputValue) {
    if let Some(property) = object.get(name) {
        property.set_value(value);
    } else {
        object.append(name, value);
    }
}

fn profile_input_value(input: &ModelProfileDocumentInput<'_>) -> CstInputValue {
    CstInputValue::Object(vec![
        ("baseUrl".to_owned(), input.base_url.into()),
        ("api".to_owned(), input.api_kind.into()),
        ("apiKey".to_owned(), input.api_key_command.into()),
        ("authHeader".to_owned(), input.auth_header.into()),
        (
            "models".to_owned(),
            CstInputValue::Array(vec![CstInputValue::Object(vec![
                ("id".to_owned(), input.model_id.into()),
                ("name".to_owned(), input.display_name.into()),
                ("reasoning".to_owned(), input.reasoning.into()),
                (
                    "thinkingLevelMap".to_owned(),
                    CstInputValue::Object(vec![(
                        "max".to_owned(),
                        if input.max_maps_to_ultra {
                            "ultra".into()
                        } else {
                            "max".into()
                        },
                    )]),
                ),
                (
                    "input".to_owned(),
                    if input.images {
                        CstInputValue::Array(vec!["text".into(), "image".into()])
                    } else {
                        CstInputValue::Array(vec!["text".into()])
                    },
                ),
                ("contextWindow".to_owned(), input.context_window.into()),
                ("maxTokens".to_owned(), input.max_tokens.into()),
            ])]),
        ),
    ])
}

fn finish_edit(root: &CstRootNode, had_bom: bool) -> Result<Vec<u8>, ConfigDocumentError> {
    let edited = root.to_string();
    let verified = parse_unique_json(&edited)?;
    if !verified.is_object() {
        return Err(ConfigDocumentError::RootNotObject);
    }

    let mut output = Vec::with_capacity(edited.len() + usize::from(had_bom) * UTF8_BOM.len());
    if had_bom {
        output.extend_from_slice(UTF8_BOM);
    }
    output.extend_from_slice(edited.as_bytes());
    Ok(output)
}

#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut value = String::with_capacity(digest.len() * 2);
    for byte in digest {
        let _ = write!(value, "{byte:02x}");
    }
    value
}

fn text_without_bom(bytes: &[u8]) -> Result<&str, ConfigDocumentError> {
    let content = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    str::from_utf8(content).map_err(ConfigDocumentError::InvalidUtf8)
}

fn strict_parse_options() -> ParseOptions {
    ParseOptions {
        allow_comments: false,
        allow_loose_object_property_names: false,
        allow_trailing_commas: false,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
    }
}

fn parse_unique_json(text: &str) -> Result<Value, ConfigDocumentError> {
    serde_json::from_str::<UniqueValue>(text)
        .map(|value| value.0)
        .map_err(ConfigDocumentError::InvalidJson)
}

struct UniqueValue(Value);

impl<'de> Deserialize<'de> for UniqueValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(UniqueValueVisitor)
    }
}

struct UniqueValueVisitor;

impl<'de> Visitor<'de> for UniqueValueVisitor {
    type Value = UniqueValue;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a JSON value without duplicate object keys")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::Bool(value)))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::Number(Number::from(value))))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::Number(Number::from(value))))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Number::from_f64(value)
            .map(Value::Number)
            .map(UniqueValue)
            .ok_or_else(|| E::custom("non-finite number is not valid JSON"))
    }

    fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        self.visit_string(value.to_owned())
    }

    fn visit_string<E>(self, value: String) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::String(value)))
    }

    fn visit_none<E>(self) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::Null))
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E> {
        Ok(UniqueValue(Value::Null))
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut values = Vec::new();
        while let Some(value) = sequence.next_element::<UniqueValue>()? {
            values.push(value.0);
        }
        Ok(UniqueValue(Value::Array(values)))
    }

    fn visit_map<A>(self, mut object: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut keys = HashSet::new();
        let mut values = Map::new();
        while let Some(key) = object.next_key::<String>()? {
            if !keys.insert(key.clone()) {
                return Err(de::Error::custom(format!("duplicate object key {key:?}")));
            }
            let value = object.next_value::<UniqueValue>()?;
            values.insert(key, value.0);
        }
        Ok(UniqueValue(Value::Object(values)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_only_model_defaults_and_preserves_bom_and_crlf() {
        let original = b"\xEF\xBB\xBF{\r\n  \"unknown\": { \"nested\": true },\r\n  \"defaultProvider\": \"old\",\r\n  \"defaultModel\": \"old-model\"\r\n}\r\n";
        let edited = edit_model_defaults(original, "new-provider", "new-model")
            .expect("document should edit");
        let text = str::from_utf8(&edited[UTF8_BOM.len()..]).expect("edited JSON should be UTF-8");

        assert!(edited.starts_with(UTF8_BOM));
        assert!(text.contains("\"unknown\": { \"nested\": true }"));
        assert!(text.contains("\"defaultProvider\": \"new-provider\""));
        assert!(text.contains("\"defaultModel\": \"new-model\""));
        assert!(!text.replace("\r\n", "").contains('\n'));
    }

    #[test]
    fn adds_missing_defaults_without_rebuilding_unknown_fields() {
        let original = br#"{"unknown":{"keep":[1,2,3]}}"#;
        let edited = edit_model_defaults(original, "provider", "model")
            .expect("missing fields should be added");
        let parsed = ParsedDocument::parse(&edited).expect("edited document should parse");
        assert_eq!(
            parsed.value["unknown"]["keep"],
            serde_json::json!([1, 2, 3])
        );
        assert_eq!(parsed.value["defaultProvider"], "provider");
        assert_eq!(parsed.value["defaultModel"], "model");
    }

    #[test]
    fn rejects_duplicate_keys_at_any_depth() {
        let error = ParsedDocument::parse(br#"{"outer":{"key":1,"key":2}}"#)
            .expect_err("duplicates should fail closed");
        assert!(matches!(error, ConfigDocumentError::InvalidJson(_)));
    }

    #[test]
    fn updates_one_managed_provider_without_rewriting_unknown_fields() {
        let original = br#"{
  "unknownRoot": { "keep": true },
  "providers": {
    "managed": {
      "baseUrl": "https://old.invalid/v1",
      "api": "openai-responses",
      "apiKey": "!old-helper get old-id",
      "unknownProvider": 42,
      "models": [{
        "id": "model-a",
        "name": "Old name",
        "unknownModel": [1, 2, 3]
      }]
    },
    "external": { "unknown": "untouched" }
  }
}
"#;
        let edited = upsert_model_profile(
            original,
            &ModelProfileDocumentInput {
                provider: "managed",
                model_id: "model-a",
                display_name: "Managed A",
                base_url: "https://provider.invalid/v1",
                api_kind: "openai-responses",
                api_key_command: "!pi-switch-secret get 00000000-0000-4000-8000-000000000000",
                auth_header: true,
                reasoning: true,
                images: true,
                max_maps_to_ultra: true,
                context_window: 200_000,
                max_tokens: 32_000,
            },
            true,
        )
        .expect("managed profile should update");
        let text = String::from_utf8(edited).expect("edited profile should remain UTF-8");

        assert!(text.contains("\"unknownRoot\": { \"keep\": true }"));
        assert!(text.contains("\"unknownProvider\": 42"));
        assert!(text.contains("\"unknownModel\": [1, 2, 3]"));
        assert!(text.contains("\"external\": { \"unknown\": \"untouched\" }"));
        assert!(text.contains("\"name\": \"Managed A\""));
        assert!(text.contains("\"max\": \"ultra\""));
        assert!(!text.contains("https://old.invalid/v1"));
    }

    #[test]
    fn creates_and_removes_only_the_selected_provider() {
        let input = ModelProfileDocumentInput {
            provider: "managed",
            model_id: "model-a",
            display_name: "Managed A",
            base_url: "https://provider.invalid/v1",
            api_kind: "anthropic-messages",
            api_key_command: "!pi-switch-secret get 00000000-0000-4000-8000-000000000000",
            auth_header: false,
            reasoning: false,
            images: false,
            max_maps_to_ultra: false,
            context_window: 128_000,
            max_tokens: 16_384,
        };
        let created = upsert_model_profile(
            br#"{"providers":{"external":{"keep":true}}}"#,
            &input,
            false,
        )
        .expect("managed profile should be created");
        let removed =
            delete_model_profile(&created, "managed").expect("managed profile should be removed");
        let parsed = ParsedDocument::parse(&removed).expect("result should parse");

        assert_eq!(parsed.value["providers"]["external"]["keep"], true);
        assert!(parsed.value["providers"].get("managed").is_none());
    }

    #[test]
    fn edits_only_the_scoped_thinking_level() {
        let original = b"{\r\n  \"unknown\": { \"preserve\": true },\r\n  \"defaultThinkingLevel\": \"medium\"\r\n}\r\n";
        let edited = edit_thinking_level(original, "max").expect("thinking level should edit");
        let text = String::from_utf8(edited).expect("settings should remain UTF-8");

        assert!(text.contains("\"unknown\": { \"preserve\": true }"));
        assert!(text.contains("\"defaultThinkingLevel\": \"max\""));
        assert!(!text.replace("\r\n", "").contains('\n'));
    }
}
