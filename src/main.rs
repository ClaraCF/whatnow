use clap::Parser;

use crate::model::error::WhatnowError;

mod app;
mod cli;
mod model;
mod utils;

fn main() -> Result<(), WhatnowError> {
    // Parse cli arguments
    let cli = cli::Cli::parse();

    let config_home = utils::get_config_home().expect("a config home");
    let data_home = utils::get_data_home().expect("a data home");

    app::App::new(config_home, data_home).run(cli)
}
