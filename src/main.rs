#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let builtin = ["exit", "type", "echo"];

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
            if builtin.contains(&argument) {
                println!("{} is a shell builtin", argument);
            } else {
                println!("{}: not found", argument)
            }
        } else {
            println!("{}: command not found", command);
        }
    }
}
