mod shard;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Move rows between database shards")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[command(about = "Show which keys move when the shard count changes")]
    Plan {
        #[arg(long, help = "Current number of shards")]
        from: u32,
        #[arg(long, help = "Target number of shards")]
        to: u32,
        #[arg(long, default_value_t = 1000, help = "Number of keys to simulate")]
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
