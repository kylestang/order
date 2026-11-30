use std::{env, process::{Command, exit}};

const USAGE: &str = "";

fn main() {
    let mut args = env::args();
    args.next().expect("order: the program doesn't have a name");
    let command_name = args.next().unwrap_or_else(|| String::from("-h"));

    if command_name == "-h" || command_name == "--help" {
        println!("{}", USAGE);
        return;
    }

    let mut command = Command::new(command_name);
    let static_args: Vec<String> = args.by_ref().take_while(|s| s != "--").collect();
    let substitutions: Vec<String> = args.collect();

    let result = static_args.iter().map(|arg| substitute(arg, &substitutions));
    command.args(result);

    let status = command.status().expect("order: failed to execute command");
    if let Some(code) = status.code() {
        exit(code)
    }

    eprintln!("order: command returned unrecognized result: {:?}", status);
    exit(1);
}

fn substitute<'a>(arg: &'a String, substitutions: &'a Vec<String>) -> &'a str {
    if arg.starts_with("{") && arg.ends_with("}") {
        let parsed: usize = arg[1..arg.len() - 1].parse().expect("order: couldn't parse substitution");
        return substitutions.get(parsed - 1).expect("order: invalid substitution number");
    }

    if arg.starts_with("\\{") && arg.ends_with("}") {
        return &arg[1..];
    }

    return &arg
}
