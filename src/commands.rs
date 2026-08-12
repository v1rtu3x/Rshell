use std::process::Command;

pub fn execute(input: &str) {
    if let Some(args) = input.strip_prefix("echo ") {
        println!("{}", args);

    } else if let Some(command_name) = input.strip_prefix("type ") {
        handle_type(command_name);

    } else {
        run_external(input);
    }
}

fn handle_type(command_name: &str) {
    if ["exit", "echo", "type"].contains(&command_name) {
        println!("{} is a shell builtin", command_name);

    } else if let Ok(path) = which::which(command_name) {
        println!("{} is {}", command_name, path.display());

    } else {
        println!("{}: not found", command_name);
    }
}

fn run_external(input: &str) {
    let parts: Vec<&str> = input.split_whitespace().collect();

    let program = parts[0];
    let args = &parts[1..];

    if which::which(program).is_ok() {
        Command::new(program)
            .args(args)
            .status()
            .unwrap();
    } else {
        println!("{}: command not found", program);
    }
}