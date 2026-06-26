use signal_router::{
    route_signal, CrisisTier, RawSignal, RouteDecision, RoutingPolicy, SignalKind,
};

fn signal(text: &str, tags: &[&str]) -> RawSignal {
    RawSignal {
        signal_id: "sig".into(),
        source_type: "generic".into(),
        source_id: "source".into(),
        occurred_at_utc: "2026-06-13T00:00:00Z".into(),
        actor: Some("actor".into()),
        text: text.into(),
        tags: tags.iter().map(|tag| tag.to_string()).collect(),
        trace_id: Some("trace".into()),
    }
}

#[test]
fn repeated_question_routes_to_content_gap() {
    let receipt = route_signal(
        &signal("How do I connect it?", &[]),
        &RoutingPolicy::default(),
    )
    .unwrap();
    assert_eq!(receipt.kind, SignalKind::RepeatedQuestion);
    assert_eq!(receipt.decision, RouteDecision::ContentGapBrief);
    assert_eq!(receipt.crisis_tier, CrisisTier::Normal);
    assert!(!receipt.human_review_required);
}

#[test]
fn sales_signal_routes_to_business_intelligence() {
    let receipt = route_signal(
        &signal("Can I get pricing and a demo?", &[]),
        &RoutingPolicy::default(),
    )
    .unwrap();
    assert_eq!(receipt.kind, SignalKind::SalesSignal);
    assert_eq!(receipt.decision, RouteDecision::BusinessIntelligenceOrCrm);
}

#[test]
fn legal_threat_full_stops() {
    let receipt = route_signal(
        &signal("My lawyer is filing a lawsuit", &[]),
        &RoutingPolicy::default(),
    )
    .unwrap();
    assert_eq!(receipt.kind, SignalKind::LegalThreat);
    assert_eq!(receipt.crisis_tier, CrisisTier::FullStop);
    assert_eq!(receipt.decision, RouteDecision::StopProcessing);
    assert!(receipt.human_review_required);
}
