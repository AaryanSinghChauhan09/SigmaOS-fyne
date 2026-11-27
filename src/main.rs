#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "fyne-gui", about = "SigmaOS Fyne GUI toolkit")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("fyne-gui: no entries configured."),
        Commands::Status => println!("fyne-gui: ready."),
    }
}
