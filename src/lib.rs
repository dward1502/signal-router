pub mod classifier;
pub mod policy;
pub mod receipt;
pub mod schema;
pub mod types;

pub use classifier::classify_signal;
pub use policy::{route_signal, RoutingPolicy};
pub use receipt::RouteReceipt;
pub use types::{CrisisTier, RawSignal, RouteDecision, SignalKind, SignalRouterError};
