use std::io::{self, Write};

use crate::commands;

pub fn run() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let input = command.trim();

        if input.is_empty() {
            continue;
        }

        if input == "exit" {
            break;
        }

        commands::execute(input);
    }
}