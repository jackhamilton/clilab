use clilab::*;

cli_builder!(
    default = run;
    commands = [
        CLICommand {
            short_keyword: Some("r"),
            keyword: "run",
            description: "runs the test command",
            command: run,
            // This flag will only work if passed alongside a run command, and will only appear in
            // runtime_args for the run command's handler.
            command_specific_flags: vec![
                CLIFlag {
                    short_flag: "m",
                    long_flag: "message",
                    description: "Message printed on run",
                    argument_name: Some("message")
                },
            ]
         },
        CLICommand {
            short_keyword: None,
            keyword: "no_flags",
            description: "command that doesn't take flags as a parameter",
            command: |_| doesnt_need_flag_parameter(),
            command_specific_flags: vec![]
         },
     ];
     flags = [
         CLIFlag {
             short_flag: "u",
             long_flag: "useless",
             description: "useless general flag!",
             // Doesn't take an argument
             argument_name: None,
         },
     ];
);

pub fn run(runtime_flags: &Vec<CLIFlagType>) {
    let message_flag = flag_utils::get_argument_for_first_flag_matching("message", runtime_flags);
    match message_flag {
        None => panic!("No message provided!"),
        Some(message) => println!("{}", message),
    }
}

pub fn doesnt_need_flag_parameter() {
    println!("Look ma, no flags!")
}
