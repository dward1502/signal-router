# signal-router

![signal-router banner](assets/banner.svg)

`signal-router` is a self-contained Rust library and CLI for turning generic
incoming events into typed routing receipts. It does not know about Discord,
Slack, email, queues, CRMs, help desks, or a specific database. Adapters provide
a `RawSignal`; this crate classifies it, applies policy, and returns a
machine-readable `RouteReceipt`.

The reusable part is the routing contract, not the source of the data. That
makes the crate useful anywhere you need deterministic triage for comments,
support messages, customer feedback, sales intent, legal threats, or generic
operator signals.

## Why use it?

Public-facing systems often collect signals from many channels. Without a small
routing contract, every adapter ends up re-implementing the same triage logic.
`signal-router` keeps that logic in one portable place:

- normalize arbitrary input as `RawSignal`;
- classify common signal kinds;
- apply conservative crisis/legal/safety routing policy;
- emit a typed receipt for logging, review, or downstream workflows;
- keep channel-specific integrations outside the core crate.

## Install

```bash
git clone <your-fork-or-repo-url> signal-router
cd signal-router
cargo build --release
```

Run from source during development:

```bash
cargo run -- route examples/repeated-question.json
cargo run -- route examples/legal-threat.json
```

## CLI

```bash
signal-router route <raw-signal.json>
signal-router schema raw-signal
signal-router schema route-receipt
```

Exit codes:

| Code | Meaning |
| ---: | --- |
| `0` | Route receipt generated without hold/review. |
| `2` | Route generated and human review is required. |
| `3` | Route generated and processing should stop. |
| `65` | Invalid input. |
| `70` | Internal error. |

## Example output

```json
{
  "schema_version": "signal-router.receipt.v1",
  "signal_id": "sig-001",
  "source_type": "generic_comment",
  "kind": "repeated_question",
  "decision": "content_gap_brief",
  "crisis_tier": "normal",
  "human_review_required": false,
  "export_state": true,
  "reason": "question routed to content gap workflow",
  "trace_id": "trace-sig-001"
}
```

## Library usage

```rust
use signal_router::{route_signal, RawSignal, RoutingPolicy};

let signal: RawSignal = serde_json::from_str(signal_json)?;
let receipt = route_signal(&signal, &RoutingPolicy::default())?;

println!("{}", serde_json::to_string_pretty(&receipt)?);
```

## Routing model

The default classifier recognizes broad, adapter-neutral signal kinds:

- repeated questions;
- sales intent;
- product feedback;
- negative sentiment;
- legal threats;
- unknown signals.

The default policy routes legal threats to a full stop, negative sentiment to
human review, repeated questions to a content-gap workflow, sales intent to CRM
or business intelligence, and product feedback to product/operations review.

This crate is intentionally simple. You can replace or wrap the classifier,
store receipts wherever you want, and connect any source adapter that can emit a
`RawSignal` JSON object.

## Examples

The `examples/` directory includes:

- `repeated-question.json` for content-gap routing;
- `legal-threat.json` for full-stop escalation;
- additional fixtures can be added for sales, feedback, and support adapters.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo doc --no-deps
```

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your
option.
