use crate::{CLIFlag, CLIFlagType, CLIRuntime, prebuilt::help::print_help};

pub fn main_hook(runtime: &CLIRuntime) {
    let args: ::std::vec::Vec<::std::string::String> = std::env::args().skip(1).collect();
    let mut decoded_flags: ::std::vec::Vec<CLIFlagType> = vec![];
    let mut decoded_commands: ::std::vec::Vec<fn(&::std::vec::Vec<CLIFlagType>)> = vec![];

    let mut flag_awaiting_argument: Option<&CLIFlag> = None;

    for arg in args {
        if arg.starts_with("--") {
            if let Some(flag) = flag_awaiting_argument {
                eprintln!(
                    "Expected argument for flag {}, instead found {}",
                    flag.long_flag, arg
                );
                print_help(&runtime);
                ::std::process::exit(2);
            } else if let Some(matching_flag) = runtime
                .flags
                .iter()
                .filter(|item| item.long_flag == arg.strip_prefix("--").expect("Unknown error in CLI builder - could not strip checked argument prefix"))
                .next()
            {
                if matching_flag.argument_name.is_some() {
                    flag_awaiting_argument = Some(matching_flag)
                } else {
                    decoded_flags.push(CLIFlagType::UnargumentedFlag(matching_flag.clone()));
                }
            } else {
                eprintln!("No matching supported argument {}", arg);
                print_help(&runtime);
                ::std::process::exit(2);
            }
        } else if arg.starts_with("-") {
            if let Some(flag) = flag_awaiting_argument {
                eprintln!(
                    "Expected argument for flag {}, instead found {}",
                    flag.short_flag, arg
                );
                print_help(&runtime);
                ::std::process::exit(2);
            } else if let Some(matching_flag) = runtime
                .flags
                .iter()
                .filter(|item| item.short_flag == arg.strip_prefix("-").expect("Unknown error in CLI builder - could not strip checked argument prefix"))
                .next()
            {
                if matching_flag.argument_name.is_some() {
                    flag_awaiting_argument = Some(matching_flag)
                } else {
                    decoded_flags.push(CLIFlagType::UnargumentedFlag(matching_flag.clone()));
                }
            } else {
                eprintln!("No matching supported argument {}", arg);
                print_help(&runtime);
                ::std::process::exit(2);
            }
        } else if let Some(flag) = flag_awaiting_argument {
            decoded_flags.push(CLIFlagType::ArgumentedFlag(flag.clone(), arg));
            flag_awaiting_argument = None;
        } else if let Some(matching_command) = runtime
            .commands
            .iter()
            .filter(|command| {
                command
                    .short_keyword
                    .and_then(|short_keyword| Some(short_keyword == arg))
                    .unwrap_or(false)
                    || command.keyword == arg
            })
            .next()
        {
            decoded_commands.push(matching_command.command)
        } else {
            eprintln!("No matching supported argument {}", arg);
            print_help(&runtime);
            ::std::process::exit(2);
        }
    }

    if let Some(flag) = flag_awaiting_argument.as_ref() {
        eprintln!(
            "error: option '--{}' (-{}) requires an argument\n",
            flag.long_flag, flag.short_flag
        );
        print_help(&runtime);
        ::std::process::exit(2);
    }

    if decoded_commands.is_empty() {
        if let Some(default_command) = runtime.default_command {
            default_command(&decoded_flags)
        }
    } else {
        for command in decoded_commands {
            command(&decoded_flags);
        }
    }
}
