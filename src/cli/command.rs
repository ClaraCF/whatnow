use chrono::NaiveDate;
use clap::{Parser, Subcommand};

use crate::core::checklist::ChecklistId;
use crate::core::task::{Priority, TaskId};

use super::help;

#[derive(Parser)]
#[command(version, about = help::CLI_ABOUT, long_about = help::CLI_LONG_ABOUT)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    #[command(about = help::checklist::ABOUT, long_about = help::checklist::LONG_ABOUT)]
    Checklist {
        #[command(subcommand)]
        subcommand: ChecklistSubcommand,
    },

    #[command(about = help::task::ABOUT, long_about = help::task::LONG_ABOUT)]
    Task {
        #[command(subcommand)]
        subcommand: TaskSubcommand,
    },
}

#[derive(Subcommand, Debug)]
#[command(about = help::checklist::ABOUT, long_about = help::checklist::LONG_ABOUT)]
pub enum ChecklistSubcommand {
    #[command(
        about = help::checklist::create::ABOUT,
        long_about = help::checklist::create::LONG_ABOUT,
        after_help = help::checklist::create::AFTER_HELP,
    )]
    Create {
        /// The name of the checklist
        name: String,
    },

    #[command(
        about = help::checklist::list::ABOUT,
        long_about = help::checklist::list::LONG_ABOUT,
        after_help = help::checklist::list::AFTER_HELP,
        visible_aliases = ["ls"],
    )]
    List,

    #[command(
        about = help::checklist::rename::ABOUT,
        long_about = help::checklist::rename::LONG_ABOUT,
        after_help = help::checklist::rename::AFTER_HELP,
    )]
    Rename {
        #[arg(short, long)]
        checklist_id: ChecklistId,
        new_name: String,
    },

    #[command(
        about = help::checklist::delete::ABOUT,
        long_about = help::checklist::delete::LONG_ABOUT,
        after_help = help::checklist::delete::AFTER_HELP,
        visible_aliases = ["remove", "del", "rm"],
    )]
    Delete {
        #[arg(short, long)]
        checklist_id: ChecklistId,
    },
}

#[derive(Subcommand, Debug)]
#[command(about = help::task::ABOUT, long_about = help::task::LONG_ABOUT)]
pub enum TaskSubcommand {
    #[command(
        about = help::task::add::ABOUT,
        long_about = help::task::add::LONG_ABOUT,
        after_help = help::task::add::AFTER_HELP,
        visible_aliases = ["create"],
    )]
    Add {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long)]
        description: String,

        #[arg(short, long)]
        priority: Option<Priority>,

        #[arg(short = 'D', long, value_parser = parse_date)]
        deadline: Option<NaiveDate>,
    },

    #[command(
        about = help::task::list::ABOUT,
        long_about = help::task::list::LONG_ABOUT,
        after_help = help::task::list::AFTER_HELP,
        visible_aliases = ["ls"],
    )]
    List {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,
        //TODO: print_id: Option<bool>,
        // TODO: Add filter options
    },

    #[command(
        about = help::task::edit::ABOUT,
        long_about = help::task::edit::LONG_ABOUT,
        after_help = help::task::edit::AFTER_HELP,
    )]
    Edit {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,

        #[arg(short, long)]
        description: Option<String>,

        #[arg(short, long)]
        priority: Option<Priority>,

        #[arg(short = 'D', long, value_parser = parse_date)]
        deadline: Option<NaiveDate>,
    },

    #[command(
        about = help::task::move_::ABOUT,
        long_about = help::task::move_::LONG_ABOUT,
        after_help = help::task::move_::AFTER_HELP,
        visible_aliases = ["mv"],
    )]
    Move {
        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,

        #[arg(
            short = 's',
            long = "source",
            visible_alias = "from",
            value_name = "CURRENT CHECKLIST ID"
        )]
        checklist_id: ChecklistId,

        #[arg(
            short = 'd',
            long = "dest",
            visible_alias = "to",
            value_name = "NEW CHECKLIST ID"
        )]
        new_checklist_id: ChecklistId,
    },

    #[command(
        about = help::task::check::ABOUT,
        long_about = help::task::check::LONG_ABOUT,
        after_help = help::task::check::AFTER_HELP,
    )]
    Check {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,
    },

    #[command(
        about = help::task::uncheck::ABOUT,
        long_about = help::task::uncheck::LONG_ABOUT,
        after_help = help::task::uncheck::AFTER_HELP,
    )]
    Uncheck {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,
    },

    #[command(
        about = help::task::toggle::ABOUT,
        long_about = help::task::toggle::LONG_ABOUT,
        after_help = help::task::toggle::AFTER_HELP,
    )]
    Toggle {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,
    },

    #[command(
        about = help::task::delete::ABOUT,
        long_about = help::task::delete::LONG_ABOUT,
        after_help = help::task::delete::AFTER_HELP,
        visible_aliases = ["remove", "del", "rm"],
    )]
    Delete {
        #[arg(short, long = "checklist", value_name = "CHECKLIST ID")]
        checklist_id: ChecklistId,

        #[arg(short, long = "task", value_name = "TASK ID")]
        task_id: TaskId,
    },
}

fn parse_date(s: &str) -> Result<NaiveDate, String> {
    NaiveDate::parse_from_str(s, "%d-%m-%Y").map_err(|e| format!("expected DD-MM-YYYY ({e})"))
}
