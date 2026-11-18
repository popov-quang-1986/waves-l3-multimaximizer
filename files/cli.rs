//! Minimal command-line interface for the Waves L3 Multimaximizer helper binary.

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
    "Waves L3 Multimaximizer v2.1.16 - Windows helper\n\
     \n\
     USAGE:\n\
         waves-l3-multimaximizer-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Waves L3 Multimaximizer\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Waves L3 Multimaximizer and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
