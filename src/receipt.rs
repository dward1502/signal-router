use crate::types::{CrisisTier, RouteDecision, SignalKind};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteReceipt {
    pub schema_version: String,
    pub signal_id: String,
    pub source_type: String,
    pub kind: SignalKind,
    pub decision: RouteDecision,
    pub crisis_tier: CrisisTier,
    pub human_review_required: bool,
    pub export_state: bool,
    pub reason: String,
    pub trace_id: Option<String>,
}

impl RouteReceipt {
    pub fn exit_code(&self) -> i32 {
        if matches!(self.crisis_tier, CrisisTier::FullStop) {
            3
        } else if self.human_review_required {
            2
        } else {
            0
        }
    }
}
