use owo_colors::OwoColorize;

use crate::{CLIFlag, CLIRuntime};

pub fn print_help(runtime: &CLIRuntime) {
    let help_header = format!(
        "------------------------ {} HELP ------------------------\n",
        env!("CARGO_PKG_NAME").to_uppercase()
    );
    println!("{}", help_header.green());

    let builtin_command_count = 3;
    let mut builtin_counter = 0;
    if !runtime.commands.is_empty() {
        println!("Commands:\n");
        println!("{}", "[BUILT IN]".green());
        for command in &runtime.commands {
            if builtin_counter == builtin_command_count {
                println!("\n{}", "[MAIN]".green());
            }
            let short_keyword_text = command
                .short_keyword
                .and_then(|keyword| Some(format!("/{}", keyword.yellow())))
                .unwrap_or("".to_string());
            println!(
                "  {}{}: {}",
                command.keyword.yellow(),
                short_keyword_text,
                command.description
            );
            let flags = &command.command_specific_flags;
            for flag in flags {
                println!("{}", get_flag_help_string(flag, "      "))
            }
            builtin_counter += 1;
        }
    }
    if !runtime.flags.is_empty() {
        println!("\nFlags:");
        for flag in &runtime.flags {
            println!("{}", get_flag_help_string(flag, "  "))
        }
    }
}

fn get_flag_help_string(flag: &CLIFlag, indentation: &str) -> String {
    let short_flag = format!("-{}", flag.short_flag);
    let long_flag = format!("--{}", flag.long_flag);
    let arg_str = match flag.argument_name.as_ref() {
        Some(argument) => format!("{indentation}    argument: {argument}"),
        None => "".to_string(),
    };
    format!(
        "{indentation}{}, {}: {}\n{}",
        short_flag.purple(),
        long_flag.purple(),
        flag.description,
        arg_str.blue()
    )
}
