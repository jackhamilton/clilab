use crate::{CLIFlag, CLIFlagType, CLIRuntime, prebuilt::help_and_exit};

enum FlagType {
    LONG,
    SHORT,
}

impl FlagType {
    fn prefix(&self) -> &'static str {
        match self {
            FlagType::LONG => "--",
            FlagType::SHORT => "-",
        }
    }
}

pub fn main_hook(runtime: &CLIRuntime) {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut decoded_flags: Vec<CLIFlagType> = vec![];
    let mut decoded_commands: Vec<fn(&Vec<CLIFlagType>)> = vec![];

    let mut flag_awaiting_argument: Option<&CLIFlag> = None;
    let mut allowed_flags = runtime.flags.clone();
    let mut all_flags_including_disallowed: Vec<CLIFlag> = allowed_flags.clone();
    all_flags_including_disallowed.extend(
        runtime
            .commands
            .iter()
            .flat_map(|command| command.command_specific_flags.clone()),
    );

    let mut non_command_args: Vec<String> = vec![];

    let mut prev_processed_arg: Option<String> = None;
    // need to decode commands first to build the allowed flags list
    for arg in args {
        if let Some(matching_command) = runtime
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
            // make sure this isn't a flag argument
            if let Some(prev_processed_arg) = prev_processed_arg
                && let Some(flag) =
                    get_equivalent_flag(&all_flags_including_disallowed, &prev_processed_arg)
                && flag.argument_name.is_some()
            {
                // last arg was a flag expecting an arg, this is an arg. but it matches an arg
                println!(
                    "Argument {} matches an existing command, but comes after a flag that expects an argument. Treating it as an argument.",
                    matching_command.keyword
                )
            } else {
                decoded_commands.push(matching_command.command);
                allowed_flags.extend(matching_command.command_specific_flags.clone());
            }
        } else {
            non_command_args.push(arg.clone());
        }
        prev_processed_arg = Some(arg);
    }

    for arg in non_command_args {
        if let Some(flag) = flag_awaiting_argument {
            if arg.starts_with(FlagType::SHORT.prefix()) || arg.starts_with(FlagType::LONG.prefix())
            {
                eprintln!(
                    "Warning: {arg} is placed as an argument to flag --{}, but may be meant to be its own flag.",
                    flag.long_flag
                )
            }
            decoded_flags.push(CLIFlagType::ArgumentedFlag(flag.clone(), arg));
            flag_awaiting_argument = None;
        } else {
            process_arg_if_valid_flag(
                &arg,
                &mut flag_awaiting_argument,
                &mut decoded_flags,
                &allowed_flags,
                runtime,
            );
        }
    }

    // Cleanup - if there's a dangling flag that requires an argument, error
    if let Some(flag) = flag_awaiting_argument.as_ref() {
        eprintln!(
            "error: option '--{}' (-{}) requires an argument\n",
            flag.long_flag, flag.short_flag
        );
        help_and_exit(&runtime, 2);
    }

    // Cleanup - execute commands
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

fn flag_type(arg: &str) -> Option<FlagType> {
    if arg.starts_with(FlagType::LONG.prefix()) {
        // needs to be parsed first since short also starts with "-"
        Some(FlagType::LONG)
    } else if arg.starts_with(FlagType::SHORT.prefix()) {
        Some(FlagType::SHORT)
    } else {
        None
    }
}

fn flag_equivalent(flag_type: &FlagType, arg: &str, item: &CLIFlag) -> bool {
    let comparison_flag = match flag_type {
        FlagType::LONG => item.long_flag,
        FlagType::SHORT => item.short_flag,
    };
    let stripped_flag = arg
        .strip_prefix(flag_type.prefix())
        .expect("Unknown error in CLI builder - could not strip checked argument prefix");
    comparison_flag == stripped_flag
}

// currently unused
fn equivalent_flag_exists(flags: &Vec<CLIFlag>, arg: &str) -> bool {
    let flag_type = flag_type(arg);
    match flag_type {
        Some(flag_type) => flags
            .iter()
            .map(|item| flag_equivalent(&flag_type, arg, item))
            .fold(false, |a, b| a || b),
        None => false,
    }
}

fn get_equivalent_flag(flags: &Vec<CLIFlag>, arg: &str) -> Option<CLIFlag> {
    let flag_type = flag_type(arg);
    match flag_type {
        Some(flag_type) => flags
            .iter()
            .filter(|item| flag_equivalent(&flag_type, arg, item))
            .cloned()
            .last(),
        None => None,
    }
}

fn process_arg_if_valid_flag<'a>(
    arg: &str,
    flag_awaiting_argument: &mut Option<&'a CLIFlag>,
    decoded_flags: &mut Vec<CLIFlagType>,
    available_flags: &'a Vec<CLIFlag>,
    runtime: &'a CLIRuntime,
) {
    if let Some(flag_type) = flag_type(arg) {
        if let Some(flag) = flag_awaiting_argument {
            // Passed item starts with a flag prefix, but was expected to be an argument to a flag
            eprintln!(
                "Expected argument for flag {}, instead found {}",
                flag.long_flag, arg
            );
            help_and_exit(&runtime, 2);
        } else if let Some(matching_flag) = available_flags
            .iter()
            .filter(|item| flag_equivalent(&flag_type, arg, item))
            .next()
        {
            // IS a flag
            if matching_flag.argument_name.is_some() {
                *flag_awaiting_argument = Some(matching_flag)
            } else {
                decoded_flags.push(CLIFlagType::UnargumentedFlag(matching_flag.clone()));
            }
        } else {
            // Isnt a flag or a command or an argument to a flag that matches the allowed set
            eprintln!("No matching supported argument {}", arg);
            help_and_exit(&runtime, 2);
        }
    } else {
        eprintln!("Could not parse argument {}", arg);
        help_and_exit(&runtime, 2);
    }
}
