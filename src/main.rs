use clap::{Parser, Subcommand};
use signal_router::{route_signal, schema, RawSignal, RoutingPolicy};
use std::{fs, process};

#[derive(Debug, Parser)]
#[command(name = "signal-router")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    Route { raw_signal: String },
    Schema { name: String },
}

fn main() {
    let cli = Cli::parse();
    let code = match cli.command {
        Command::Route { raw_signal } => run_route(&raw_signal),
        Command::Schema { name } => run_schema(&name),
    };
    process::exit(code);
}

fn run_route(path: &str) -> i32 {
    let signal: RawSignal = match read_json(path) {
        Ok(signal) => signal,
        Err(error) => {
            eprintln!("{error}");
            return 65;
        }
    };
    let receipt = match route_signal(&signal, &RoutingPolicy::default()) {
        Ok(receipt) => receipt,
        Err(error) => {
            eprintln!("{error}");
            return 65;
        }
    };
    match serde_json::to_string_pretty(&receipt) {
        Ok(output) => println!("{output}"),
        Err(error) => {
            eprintln!("failed to serialize route receipt: {error}");
            return 70;
        }
    }
    receipt.exit_code()
}

fn run_schema(name: &str) -> i32 {
    match schema::schema(name) {
        Some(schema) => {
            println!("{schema}");
            0
        }
        None => {
            eprintln!("unknown schema: {name}");
            65
        }
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, String> {
    let content =
        fs::read_to_string(path).map_err(|error| format!("failed to read {path}: {error}"))?;
    serde_json::from_str(&content).map_err(|error| format!("failed to parse {path}: {error}"))
}
