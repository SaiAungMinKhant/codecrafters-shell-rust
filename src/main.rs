#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::{Command, exit};
use std::{
    env,
    path::{Path, PathBuf},
};
use std::{fs, os::unix::fs::PermissionsExt};

const BUILT_IN_COMMANDS: [&str; 3] = ["exit", "type", "echo"];

fn find_in_path(command: &str) -> Option<PathBuf> {
    let path = match env::var("PATH") {
        Ok(val) => val,
        Err(_) => return None,
    };
    let paths = path.split(":");
    for dir in paths {
        let candidate = Path::new(dir).join(command);
        let is_executable = match fs::metadata(&candidate) {
            Ok(m) => m.permissions().mode() & 0o111 != 0,
            Err(_) => false,
        };
        if is_executable {
            return Some(candidate);
        }
    }
    None
}

fn handle_type(argument: &str) {
    if BUILT_IN_COMMANDS.contains(&argument) {
        println!("{} is a shell builtin", argument);
    } else if let Some(p) = find_in_path(argument) {
        println!("{} is {}", argument, p.display());
    } else {
        println!("{}: not found", argument)
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_string();
        let input_vec: Vec<_> = input.split(" ").collect();

        let command = input_vec[0];
        if input_vec.len() >= 1 {
            if let Some(path) = find_in_path(command) {
                let output = Command::new(path)
                    .arg(input_vec[1])
                    .arg(input_vec[2])
                    .output()
                    .expect("failed to execute process");
            }
        }

        if !BUILT_IN_COMMANDS.contains(&command) {
            println!("{}: command not found", input);
            continue;
        }

        if command == "exit" {
            exit(0);
        }
        if command == "echo" {
            let argument = input_vec[1..].join(" ");
            println!("{}", argument);
        }
        if command == "type" && input_vec.len() >= 2 {
            handle_type(input_vec[1]);
        }
    }
}
