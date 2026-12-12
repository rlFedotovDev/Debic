use debic_core::{distribution_id, DebArchive, VERSION};
use std::env;
use std::path::Path;
use std::process::ExitCode;

fn print_help() {
    println!(
        "Debic {VERSION}\n\
         Debian Compatibility\n\n\
         USAGE:\n\
         debic <COMMAND> [ARGS]\n\n\
         COMMANDS:\n\
         help                 Show this help message\n\
         version              Show version information\n\
         inspect <FILE.deb>   List the ar members in a Debian package\n\
         host                 Print the host distribution ID\n\
         install <FILE.deb>   Reserved for future implementation (no changes made)\n\
         remove <PACKAGE>     Reserved for future implementation (no changes made)"
    );
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_help();
        return Ok(());
    };

    match command.as_str() {
        "help" | "--help" | "-h" => print_help(),
        "version" | "--version" | "-V" => println!("Debic {VERSION}"),
        "inspect" => {
            let file = args.next().ok_or_else(|| "usage: debic inspect <FILE.deb>".to_owned())?;
            if args.next().is_some() {
                return Err("inspect accepts exactly one file path".to_owned());
            }
            let archive = DebArchive::open(&file).map_err(|error| error.to_string())?;
            println!("Package archive: {}", file);
            println!("Members:");
            for member in archive.members {
                println!("  {:<24} {} bytes", member.name, member.size);
            }
            println!("\nInspection only: nothing was extracted or installed.");
        }
        "host" => match distribution_id().map_err(|error| error.to_string())? {
            Some(id) => println!("Distribution ID: {id}"),
            None => println!("Distribution ID: unavailable"),
        },
        "install" => {
            let file = args.next().ok_or_else(|| "usage: debic install <FILE.deb>".to_owned())?;
            if !Path::new(&file).exists() {
                return Err(format!("file does not exist: {file}"));
            }
            println!("Installation is not implemented yet.");
            println!("No files were extracted and no system changes were made.");
        }
        "remove" => {
            let package = args.next().ok_or_else(|| "usage: debic remove <PACKAGE>".to_owned())?;
            println!("Package removal is not implemented yet: {package}");
            println!("No system changes were made.");
        }
        other => return Err(format!("unknown command: {other}\nRun `debic --help` for usage.")),
    }

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("debic: {message}");
            ExitCode::FAILURE
        }
    }
}
