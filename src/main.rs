#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    const EXIT_COMMAND: &str = "exit";
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();
        if command.trim() == EXIT_COMMAND {
            break;
        }
        println!("{}: command not found", command.trim());
    }
}
