pub fn schema(name: &str) -> Option<&'static str> {
    match name {
        "raw-signal" => Some(include_str!("../schemas/raw-signal.schema.json")),
        "route-receipt" => Some(include_str!("../schemas/route-receipt.schema.json")),
        _ => None,
    }
}
