#[allow(unused_imports)]
use std::io::{self, Write};
use std::process::Command;

fn main() {

    loop {

        print!("$ ");

        io::stdout().flush().unwrap();

        let mut command = String::new();

        io::stdin().read_line(&mut command).unwrap();
        
        let input = command.trim();

        if command.trim() == "exit" {
            break;
        } else if let Some(args) = input.strip_prefix("echo ") {
            println!("{}", args);
        } else if let Some(command_name) = input.strip_prefix("type ") {
            if ["exit", "echo", "type"].contains(&command_name) {
                println!("{} is a shell builtin", command_name)
            } else if let Ok(path) = which::which(command_name) {
                println!("{} is {}", command_name, path.display());            
            } else {
                println!("{}: not found", command_name);
            }
        }
        else {
            let parts: Vec<&str> = input.split_whitespace().collect();
            let program = parts[0];
            let args = &parts[1..];

            if which::which(program).is_ok(){
                Command::new(program).args(args).status().unwrap();
            } else{
                println!("{}: command not found", command.trim());
            }
        }
    }
}
