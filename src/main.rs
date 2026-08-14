#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::{Command, exit};
use std::{env, path::PathBuf};
use std::{fs, os::unix::fs::PermissionsExt};

const BUILT_IN_COMMANDS: [&str; 3] = ["exit", "type", "echo"];

fn find_in_path(command: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;

    for dir in env::split_paths(&path) {
        let candidate = dir.join(command);
        let metadata = fs::metadata(&candidate);
        let is_executable = match &metadata {
            Ok(m) => m.permissions().mode() & 0o111 != 0,
            Err(_) => false,
        };
        let is_dir = match &metadata {
            Ok(m) => m.is_dir(),
            Err(_) => false,
        };
        if is_executable && !is_dir {
            return Some(candidate);
        }
    }
    None
}

fn is_executable(command: &str) -> bool {
    find_in_path(command).is_some()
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

        let bytes_read = io::stdin().read_line(&mut input).unwrap();
        if bytes_read == 0 {
            println!();
            break;
        }
        input = input.trim().to_string();
        if input.is_empty() {
            continue;
        }

        let input_vec: Vec<_> = input.split(" ").collect();
        // input_vec.iter().for_each(|x| println!("input: {}", x));
        let command = input_vec[0];
        let args = &input_vec[1..];

        if command == "exit" {
            exit(0);
        }
        if command == "echo" {
            let joined = args.join(" ");
            println!("{}", joined);
            continue;
        }
        if command == "type" && input_vec.len() >= 2 {
            handle_type(input_vec[1]);
            continue;
        }
        if !BUILT_IN_COMMANDS.contains(&command) && !is_executable(command) {
            println!("{}: command not found", command);
            continue;
        }

        let output = match Command::new(command).args(args).output() {
            Ok(o) => o,
            Err(e) => {
                eprintln!("{}: {}", command, e);
                continue;
            }
        };
        let _ = io::stdout().write_all(&output.stdout);
        let _ = io::stderr().write_all(&output.stderr);
    }
}
