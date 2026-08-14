use std::env;
use std::process::Command;

pub fn execute(input: &str) {
    if input.starts_with("echo") {
        let parts = parse_args(input);
        println!("{}", parts[1..].join(" "));

    } else if let Some(command_name) = input.strip_prefix("type ") {
        handle_type(command_name);

    } else if input == "pwd" {
        let path = env::current_dir().unwrap();
        println!("{}", path.display());

    } else if let Some(path) = input.strip_prefix("cd ") {
        if path == "~" {
            let home = env::var("HOME").unwrap();
            env::set_current_dir(home).unwrap();

        } else if env::set_current_dir(path).is_err() {
            println!("cd: {}: No such file or directory", path);
        }

    } else {
        run_external(input);
    }
}

fn handle_type(command_name: &str) {
    if ["exit", "echo", "type", "pwd", "cd"].contains(&command_name) {
        println!("{} is a shell builtin", command_name);

    } else if let Ok(path) = which::which(command_name) {
        println!("{} is {}", command_name, path.display());

    } else {
        println!("{}: not found", command_name);
    }
}

fn run_external(input: &str) {
    let parts = parse_args(input);

    let program = &parts[0];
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

fn parse_args(input: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut current = String::new();

    let mut inside_single_quotes = false;
    let mut inside_double_quotes = false;

    for c in input.chars() {
        if c == '\'' && !inside_double_quotes {
            inside_single_quotes = !inside_single_quotes;

        } else if c == '"' && !inside_single_quotes {
            inside_double_quotes = !inside_double_quotes;

        } else if c.is_whitespace()
            && !inside_single_quotes
            && !inside_double_quotes
        {
            if !current.is_empty() {
                args.push(current.clone());
                current.clear();
            }

        } else {
            current.push(c);
        }
    }

    if !current.is_empty() {
        args.push(current);
    }

    args
}