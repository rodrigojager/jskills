//! One allowance policy for the entire task, independent of attempts and operations.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Policy {
    pub work_retries: u32,
    pub infrastructure_retries: u32,
    /// Explicit non-secret routing aliases. Absent scope stays task-local.
    pub cooldown_scope: Option<crate::controller::cooldowns::Scope>,
    pub max_wait_seconds: Option<u64>,
    /// When a required check this task is responsible for fails after the task
    /// completed, the controller starts a repair attempt by itself (one work
    /// retry), then reruns the check. `false` leaves it to an operator.
    pub repair_failed_checks: bool,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            work_retries: 2,
            infrastructure_retries: 5,
            cooldown_scope: None,
            max_wait_seconds: None,
            repair_failed_checks: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Allowance {
    Initial,
    Work,
    Infrastructure,
}
impl Allowance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initial => "initial",
            Self::Work => "work",
            Self::Infrastructure => "infrastructure",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Ledger {
    pub initial: u32,
    pub work: u32,
    pub infrastructure: u32,
    pub work_limit: u32,
    pub infrastructure_limit: u32,
}
