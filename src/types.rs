use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SignalKind {
    ProductFeedback,
    SalesSignal,
    RepeatedQuestion,
    NegativeSentiment,
    LegalThreat,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RouteDecision {
    ProductOrOperations,
    BusinessIntelligenceOrCrm,
    ContentGapBrief,
    HumanReview,
    StopProcessing,
    TriageInbox,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CrisisTier {
    Normal,
    Pause,
    FullStop,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RawSignal {
    pub signal_id: String,
    pub source_type: String,
    pub source_id: String,
    pub occurred_at_utc: String,
    pub actor: Option<String>,
    pub text: String,
    pub tags: Vec<String>,
    pub trace_id: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SignalRouterError {
    #[error("raw signal field is blank: {0}")]
    BlankField(&'static str),
}

impl RawSignal {
    pub fn validate(&self) -> Result<(), SignalRouterError> {
        for (name, value) in [
            ("signal_id", self.signal_id.as_str()),
            ("source_type", self.source_type.as_str()),
            ("source_id", self.source_id.as_str()),
            ("occurred_at_utc", self.occurred_at_utc.as_str()),
            ("text", self.text.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(SignalRouterError::BlankField(name));
            }
        }
        Ok(())
    }
}
