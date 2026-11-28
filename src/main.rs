use clap::Parser;

use crate::core::error::WhatnowError;

mod app;
mod cli;
mod core;
mod utils;

fn main() -> Result<(), WhatnowError> {
    // Parse cli arguments
    let cli = cli::Cli::parse();

    let data_home = utils::get_data_home().expect("a data home");

    app::App::new().run(cli)
}
