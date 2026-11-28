use clap::Parser;
use tabled::{
    Table,
    settings::{Alignment, Modify, Panel, Style, object::Rows, themes::BorderCorrection},
};

mod cli;
mod domain;
mod utils;

use domain::checklist::Checklist;
use domain::task::Task;

fn main() {
    // Parse cli arguments
    let cli = cli::Cli::parse();

    let data_home = utils::get_data_home().expect("a data home");

    let mut checklist = Checklist::from_disk(data_home.join("Tarea.json")).unwrap();
}
