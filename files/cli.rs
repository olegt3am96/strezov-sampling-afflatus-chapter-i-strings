//! Minimal command-line interface for the Strezov Sampling Afflatus Chapter I Strings helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Strezov Sampling Afflatus Chapter I Strings v1.3.5 - Windows helper\n\
     \n\
     USAGE:\n\
         strezov-sampling-afflatus-chapter-i-strings-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Strezov Sampling Afflatus Chapter I Strings\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Strezov Sampling Afflatus Chapter I Strings and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
