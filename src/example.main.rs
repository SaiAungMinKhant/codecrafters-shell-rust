use std::env;
use std::fs;
#[allow(unused_imports)]
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::exit;

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    const BUILT_IN_COMMANDS: [&str; 3] = ["echo", "exit", "type"];
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Invalid input");
        input = input.trim().to_string();
        let command: Vec<_> = input.trim().split(" ").collect();
        match command.as_slice() {
            ["exit"] => exit(0),
            ["echo", rest @ ..] => println!("{}", rest.join(" ")),
            ["type", rest] => {
                if BUILT_IN_COMMANDS.contains(rest) {
                    println!("{} is a shell builtin", rest);
                } else if let Some(paths) = env::var_os("PATH") {
                    let mut found: bool = false;
                    for dir in env::split_paths(&paths) {
                        match fs::read_dir(&dir) {
                            Ok(entries) => {
                                for entry in entries.flatten() {
                                    if entry.file_name().to_str() == Some(rest)
                                        && entry
                                            .metadata()
                                            .map(|m| m.permissions().mode() & 0o111 != 0)
                                            .unwrap_or(false)
                                    {
                                        println!("{} is {}", rest, entry.path().display());
                                        found = true;
                                        break;
                                    }
                                }
                            }
                            Err(_e) => {}
                        }
                        if found {
                            break;
                        }
                    }
                    if !found {
                        println!("{}: not found", rest);
                    }
                }
            }
            ["type", rest @ ..] => println!("{}: not found", rest[0]),
            _ => println!("{}: command not found", input),
        }
        // io::stdout().flush().unwrap();
    }
}
