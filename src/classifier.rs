use crate::types::{RawSignal, SignalKind};

pub fn classify_signal(signal: &RawSignal) -> SignalKind {
    let text = signal.text.to_lowercase();
    if has_tag(signal, "legal")
        || contains_any(
            &text,
            &["lawyer", "lawsuit", "legal threat", "cease and desist"],
        )
    {
        SignalKind::LegalThreat
    } else if has_tag(signal, "negative")
        || contains_any(&text, &["angry", "broken", "terrible", "refund", "hate"])
    {
        SignalKind::NegativeSentiment
    } else if has_tag(signal, "sales")
        || contains_any(&text, &["pricing", "quote", "demo", "buy", "contract"])
    {
        SignalKind::SalesSignal
    } else if has_tag(signal, "question")
        || text.contains('?')
        || contains_any(&text, &["how do i", "how can i", "where is", "what is"])
    {
        SignalKind::RepeatedQuestion
    } else if has_tag(signal, "feedback")
        || contains_any(&text, &["feature", "bug", "improve", "would be better"])
    {
        SignalKind::ProductFeedback
    } else {
        SignalKind::Unknown
    }
}

fn has_tag(signal: &RawSignal, expected: &str) -> bool {
    signal
        .tags
        .iter()
        .any(|tag| tag.eq_ignore_ascii_case(expected))
}

fn contains_any(text: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| text.contains(needle))
}
