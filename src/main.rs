mod shard;

use clap::{Parser, Subcommand};

/// Move rows between database shards.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show which keys would move when the shard count changes.
    Plan {
        /// Current number of shards.
        #[arg(long)]
        from: u32,
        /// Target number of shards.
        #[arg(long)]
        to: u32,
        /// Simulate keys 0..keys.
        #[arg(long, default_value_t = 1000)]
        keys: u64,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Command::Plan { from, to, keys } => {
            let all_keys: Vec<u64> = (0..keys).collect();
            let moves = shard::build_plan(&all_keys, from, to);
            println!(
                "{} of {} keys move going from {} to {} shards",
                moves.len(),
                keys,
                from,
                to
            );
        }
    }
}
