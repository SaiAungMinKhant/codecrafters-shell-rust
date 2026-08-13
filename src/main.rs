#[allow(unused_imports)]
use std::io::{self, Write};
use std::{
    env,
    path::{Path, PathBuf},
};
use std::{fs, os::unix::fs::PermissionsExt};

fn find_in_path(command: &str) -> Option<PathBuf> {
    let path = match env::var("PATH") {
        Ok(val) => val,
        Err(_) => return None,
    };
    let paths = path.split(":");
    for dir in paths {
        let candidate = Path::new(dir).join(command);
        let metadata = fs::metadata(&candidate);
        let is_executable = match &metadata {
            Ok(m) => m.permissions().mode() & 0o111 != 0,
            Err(_) => false,
        };
        if is_executable {
            return Some(candidate);
        }
    }
    None
}

fn main() {
    const BUILT_IN_COMMANDS: [&str; 3] = ["exit", "type", "echo"];
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();

        io::stdin().read_line(&mut command).unwrap();
        command = command.trim().to_string();

        if command == "exit" {
            break;
        } else if command.starts_with("echo ") {
            println!("{}", &command[5..]);
        } else if command.starts_with("type ") {
            let argument = &command[5..];
            if BUILT_IN_COMMANDS.contains(&argument) {
                println!("{} is a shell builtin", argument);
            } else if let Some(p) = find_in_path(argument) {
                println!("{} is {}", argument, p.display());
            } else {
                println!("{}: not found", argument)
            }
        } else {
            println!("{}: command not found", command);
        }
    }
}
