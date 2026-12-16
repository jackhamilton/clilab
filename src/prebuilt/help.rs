use owo_colors::OwoColorize;

use crate::CLIRuntime;

pub fn print_help(runtime: &CLIRuntime) {
    let help_header = format!(
        "------------------------ {} Help ------------------------\n",
        env!("CARGO_PKG_NAME").to_uppercase()
    );
    println!("{}", help_header.green());
    if !runtime.commands.is_empty() {
        println!("Commands:\n");
        for command in &runtime.commands {
            let short_keyword_text = command
                .short_keyword
                .and_then(|keyword| Some(format!("/{}", keyword.yellow())))
                .unwrap_or("".to_string());
            println!(
                "\t{}{}: {}\n",
                command.keyword.yellow(),
                short_keyword_text,
                command.description
            );
        }
    }
    if !runtime.flags.is_empty() {
        println!("Flags:\n");
        for flag in &runtime.flags {
            let short_flag = format!("-{}", flag.short_flag);
            let long_flag = format!("--{}", flag.long_flag);
            let arg_str = match flag.argument_name.as_ref() {
                Some(argument) => format!("\t\targument: {argument}\n"),
                None => "".to_string(),
            };
            println!(
                "\t{}, {}: {}\n{}",
                short_flag.yellow(),
                long_flag.yellow(),
                flag.description,
                arg_str.blue()
            );
        }
    }
}
