use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum AppEnvironment {
    Development,
    Production,
    Test,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PiDetection {
    Checking,
    Available,
    Missing,
    Unsupported,
    PermissionDenied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    Global,
    Project,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum OperationStatus {
    Queued,
    Running,
    AwaitingUser,
    Succeeded,
    Failed,
    Cancelled,
    RecoveryRequired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticDto {
    pub code: String,
    pub message: String,
    pub severity: DiagnosticSeverity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ModelOrigin {
    BuiltIn,
    Custom,
    ConfiguredReference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CredentialState {
    External,
    Missing,
    EnvironmentReference,
    CommandReference,
    LiteralPresent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum ModelApiKind {
    #[serde(rename = "openai-completions")]
    OpenAiCompletions,
    #[serde(rename = "openai-responses")]
    OpenAiResponses,
    #[serde(rename = "anthropic-messages")]
    AnthropicMessages,
    #[serde(rename = "google-generative-ai")]
    GoogleGenerativeAi,
}

impl ModelApiKind {
    #[must_use]
    pub const fn as_pi_value(self) -> &'static str {
        match self {
            Self::OpenAiCompletions => "openai-completions",
            Self::OpenAiResponses => "openai-responses",
            Self::AnthropicMessages => "anthropic-messages",
            Self::GoogleGenerativeAi => "google-generative-ai",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum ThinkingLevel {
    Off,
    Minimal,
    Low,
    Medium,
    High,
    Xhigh,
    Max,
}

impl ThinkingLevel {
    #[must_use]
    pub const fn as_pi_value(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Minimal => "minimal",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Xhigh => "xhigh",
            Self::Max => "max",
        }
    }

    #[must_use]
    pub fn from_pi_value(value: &str) -> Option<Self> {
        match value {
            "off" => Some(Self::Off),
            "minimal" => Some(Self::Minimal),
            "low" => Some(Self::Low),
            "medium" => Some(Self::Medium),
            "high" => Some(Self::High),
            "xhigh" => Some(Self::Xhigh),
            "max" => Some(Self::Max),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PiContextDto {
    pub detection: PiDetection,
    pub version: Option<String>,
    pub project_label: Option<String>,
    pub project_path_label: Option<String>,
    pub trusted: Option<bool>,
    pub effective_model_label: Option<String>,
    pub effective_thinking_level: ThinkingLevel,
    pub scope: Scope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AppBootstrapDto {
    pub app_version: String,
    pub environment: AppEnvironment,
    pub pi_context: PiContextDto,
    pub recovery_required: bool,
    pub diagnostics_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OperationStateDto {
    pub id: String,
    pub label: String,
    pub status: OperationStatus,
    pub completed_units: Option<u32>,
    pub total_units: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
// These flags intentionally expose independent Pi states instead of collapsing them.
#[allow(clippy::struct_excessive_bools)]
pub struct ModelOptionDto {
    pub stable_id: String,
    pub provider: String,
    pub model_id: String,
    pub display_name: String,
    pub api_kind: Option<String>,
    pub origin: ModelOrigin,
    pub credential_state: CredentialState,
    pub available: bool,
    pub context_window_label: Option<String>,
    pub max_output_label: Option<String>,
    pub thinking: Option<bool>,
    pub images: Option<bool>,
    pub max_maps_to_ultra: bool,
    pub current_global: bool,
    pub current_project: bool,
    pub current_effective: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
// These flags describe independent mutation capabilities at different boundaries.
#[allow(clippy::struct_excessive_bools)]
pub struct ModelInventoryDto {
    pub pi_context: PiContextDto,
    pub global_revision: Option<String>,
    pub project_revision: Option<String>,
    pub global_thinking_level: Option<ThinkingLevel>,
    pub project_thinking_level: Option<ThinkingLevel>,
    pub global_writable: bool,
    pub project_writable: bool,
    pub models_revision: Option<String>,
    pub profiles_writable: bool,
    pub credential_store_available: bool,
    pub models: Vec<ModelOptionDto>,
    pub managed_profiles: Vec<ModelProfileDto>,
    pub diagnostics: Vec<DiagnosticDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
// These flags mirror independent Pi provider/model capabilities and sync health.
#[allow(clippy::struct_excessive_bools)]
pub struct ModelProfileDto {
    pub id: String,
    pub provider: String,
    pub model_id: String,
    pub display_name: String,
    pub base_url: Option<String>,
    pub api_kind: Option<ModelApiKind>,
    pub auth_header: bool,
    pub reasoning: bool,
    pub images: bool,
    pub max_maps_to_ultra: bool,
    pub context_window: Option<u32>,
    pub max_tokens: Option<u32>,
    pub credential_state: CredentialState,
    pub sort_order: u32,
    pub in_sync: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SwitchModelInputDto {
    pub provider: String,
    pub model_id: String,
    pub scope: Scope,
    pub source_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SwitchModelResultDto {
    pub operation_id: String,
    pub inventory: ModelInventoryDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SetThinkingLevelInputDto {
    pub level: ThinkingLevel,
    pub scope: Scope,
    pub source_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SetThinkingLevelResultDto {
    pub operation_id: String,
    pub inventory: ModelInventoryDto,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
// These flags are independent provider/model capabilities selected by the user.
#[allow(clippy::struct_excessive_bools)]
pub struct UpsertModelProfileInputDto {
    pub profile_id: Option<String>,
    pub provider: String,
    pub model_id: String,
    pub display_name: String,
    pub base_url: String,
    pub api_kind: ModelApiKind,
    pub auth_header: bool,
    pub reasoning: bool,
    pub images: bool,
    pub max_maps_to_ultra: bool,
    pub context_window: u32,
    pub max_tokens: u32,
    pub credential: Option<String>,
    pub source_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteModelProfileInputDto {
    pub profile_id: String,
    pub source_revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ReorderModelProfilesInputDto {
    pub profile_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ModelProfileMutationResultDto {
    pub operation_id: String,
    pub inventory: ModelInventoryDto,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_provider_ultra_out_of_the_pi_thinking_level_contract() {
        assert_eq!(ThinkingLevel::from_pi_value("ultra"), None);
        assert_eq!(
            serde_json::to_string(&ThinkingLevel::Max).expect("thinking level should serialize"),
            "\"max\""
        );
    }
}
