use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    #[serde(default)]
    pub requirements: Vec<super::graph::Requirement>,
    #[serde(default)]
    pub scheduling: crate::controller::admission::Scheduling,
    #[serde(default)]
    pub profile_defaults: crate::domain::profiles::ProfileConfig,
    pub schema_version: u32,
    pub completion: CompletionPolicy,
    pub operation_placement: crate::domain::operations::Placement,
    #[serde(default)]
    pub operations: Vec<crate::domain::operations::Operation>,
    #[serde(default)]
    pub context: crate::domain::tickets::TicketContext,
    /// Structured progress sections workers record through `jtasks progress record`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<crate::domain::progress::Config>,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CompletionPolicy {
    Judgment,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    #[serde(default)]
    pub requirements: Vec<String>,
    #[serde(default)]
    pub estimate_seconds: Option<u64>,
    #[serde(default)]
    pub reviews: crate::domain::reviews::Policy,
    #[serde(default)]
    pub recovery: crate::domain::recovery::Policy,
    /// Explicit, attributable permission for incomplete discovery, never invalidity.
    #[serde(default)]
    pub unknown_capabilities: Option<crate::executors::catalog::UnknownException>,
    #[serde(default = "default_catalog_scope")]
    pub catalog_scope: String,
    #[serde(default)]
    pub admission: crate::controller::admission::Requirements,
    pub id: String,
    pub title: String,
    #[serde(default, alias = "dependsOn")]
    pub depends_on: Vec<String>,
    #[serde(deserialize_with = "crate::domain::profiles::deserialize_selection")]
    pub executor: Executor,
    #[serde(default)]
    pub context: crate::domain::tickets::TicketContext,
}

fn default_catalog_scope() -> String {
    "native-default".into()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Executor {
    Profile {
        alias: String,
        #[serde(default)]
        overrides: crate::domain::profiles::ProfileConfig,
    },
    Codex {
        #[serde(flatten)]
        config: crate::executors::codex::CodexConfig,
    },
    Claude {
        #[serde(flatten)]
        config: crate::executors::claude::ClaudeConfig,
    },
    #[serde(rename = "opencode")]
    OpenCode {
        #[serde(flatten)]
        config: crate::executors::opencode::OpenCodeConfig,
    },
    Agy {
        #[serde(flatten)]
        config: crate::executors::agy::AgyConfig,
    },
    Fixture {
        outcome: FixtureOutcome,
        #[serde(default)]
        summary: String,
        #[serde(default)]
        delay_ms: u64,
        #[serde(default)]
        linger_ms: u64,
        #[serde(default)]
        exit_code: i32,
    },
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum FixtureOutcome {
    Completed,
    Blocked,
    Failed,
    Silent,
    Prose,
    HelperJson,
    Malformed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Completed,
    Blocked,
    Failed,
}

impl Outcome {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Blocked => "blocked",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub receipt_id: String,
    pub attempt_id: String,
    pub task_id: String,
    pub outcome: Outcome,
    pub summary: String,
}
