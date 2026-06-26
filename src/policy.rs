use crate::classifier::classify_signal;
use crate::receipt::RouteReceipt;
use crate::types::{CrisisTier, RawSignal, RouteDecision, SignalKind, SignalRouterError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoutingPolicy {
    pub negative_sentiment_pauses: bool,
    pub legal_threat_full_stop: bool,
    pub export_state: bool,
}

impl Default for RoutingPolicy {
    fn default() -> Self {
        Self {
            negative_sentiment_pauses: true,
            legal_threat_full_stop: true,
            export_state: true,
        }
    }
}

pub fn route_signal(
    signal: &RawSignal,
    policy: &RoutingPolicy,
) -> Result<RouteReceipt, SignalRouterError> {
    signal.validate()?;
    let kind = classify_signal(signal);
    let crisis_tier = crisis_tier(kind, policy);
    let decision = decision(kind, crisis_tier);
    let human_review_required =
        matches!(
            decision,
            RouteDecision::HumanReview | RouteDecision::StopProcessing
        ) || matches!(crisis_tier, CrisisTier::Pause | CrisisTier::FullStop);
    Ok(RouteReceipt {
        schema_version: "signal-router.receipt.v1".to_string(),
        signal_id: signal.signal_id.clone(),
        source_type: signal.source_type.clone(),
        kind,
        decision,
        crisis_tier,
        human_review_required,
        export_state: policy.export_state,
        reason: reason(kind, decision, crisis_tier).to_string(),
        trace_id: signal.trace_id.clone(),
    })
}

fn crisis_tier(kind: SignalKind, policy: &RoutingPolicy) -> CrisisTier {
    match kind {
        SignalKind::LegalThreat if policy.legal_threat_full_stop => CrisisTier::FullStop,
        SignalKind::NegativeSentiment if policy.negative_sentiment_pauses => CrisisTier::Pause,
        _ => CrisisTier::Normal,
    }
}

fn decision(kind: SignalKind, crisis_tier: CrisisTier) -> RouteDecision {
    match crisis_tier {
        CrisisTier::FullStop => RouteDecision::StopProcessing,
        CrisisTier::Pause => RouteDecision::HumanReview,
        CrisisTier::Normal => match kind {
            SignalKind::ProductFeedback => RouteDecision::ProductOrOperations,
            SignalKind::SalesSignal => RouteDecision::BusinessIntelligenceOrCrm,
            SignalKind::RepeatedQuestion => RouteDecision::ContentGapBrief,
            SignalKind::NegativeSentiment => RouteDecision::HumanReview,
            SignalKind::LegalThreat => RouteDecision::StopProcessing,
            SignalKind::Unknown => RouteDecision::TriageInbox,
        },
    }
}

fn reason(kind: SignalKind, decision: RouteDecision, crisis_tier: CrisisTier) -> &'static str {
    match (kind, decision, crisis_tier) {
        (_, RouteDecision::StopProcessing, CrisisTier::FullStop) => "policy full-stop matched",
        (_, RouteDecision::HumanReview, CrisisTier::Pause) => "policy pause matched",
        (SignalKind::RepeatedQuestion, RouteDecision::ContentGapBrief, _) => {
            "question routed to content gap workflow"
        }
        (SignalKind::SalesSignal, RouteDecision::BusinessIntelligenceOrCrm, _) => {
            "sales intent routed to business intelligence or CRM"
        }
        (SignalKind::ProductFeedback, RouteDecision::ProductOrOperations, _) => {
            "product feedback routed to product or operations"
        }
        _ => "signal routed to triage",
    }
}
