# What and why

This macro makes it really easy to make simple CLI programs. It handles keeping your help and version functions up to date, and even generates zsh completions for you.

# Generated command syntax

We generate a CLI with the following basic rules:
- Runnable code, e.g. commands, are alphanumeric nouns with no flag syntax. ex: ```ProgramName run```
- Short flags have one dash, ex: ```ProgramName -f```
- Long flags have two dashes, ex: ```ProgramName --flag```
- All programs have ```help```, ```version```, ```zsh_completions``` generated for you as default commands.

We generate a main function for your program, which we use to parse args and trigger functions. Any code you want to be part of the program should be exposed by providing a command that maps to the function you want to run, which should accept a `&Vec<CLIFlagType>` to read in any flags the user passes when calling it. All flags are universal. If you don't need flags, you can instead specify ```command: |_| test_command``` and then write a plain ```fn test_command() {}```.

Argument-taking flags are represented by `CLIFlagType::ArgumentedFlag(flag, value)`; other flags use `CLIFlagType::UnargumentedFlag(flag)`. You can use the ```CLIFlagType::flag()``` convenience function to just get the CLIFlag portion.

# Usage

```rust
// This provides the macro as well as a reexport of owo-colors, which we use to colorize the output.
// You should use it too!
use clilab::*;

cli_builder! {
    commands = [
        CLICommand {
            short_keyword: Some("t"),
            keyword: "test",
            description: "Run a test",
            command: test_command,
            command_specific_flags: vec![]
        },
    ];
    flags = [];
}

fn test_command(_runtime_flags: &Vec<CLIFlagType>) {
    println!("This is a test");
}
```

When run without arguments, it will trigger the built-in default, which is 'help':

```text
$ cargo run
------------------------ ProgramName Help ------------------------
Commands:

[BUILTIN]
    help/h: prints help message (you are here)
    version/v: prints tool version
    completions: prints zsh completions for compinit, add to your shell by using something like znap's fpath command

[MAIN]
    test/t: Run a test

$ cargo run -- t
This is a test
```

## With flags

```rust
use clilab::*;

cli_builder! {
    commands = [
        CLICommand {
            short_keyword: Some("t"),
            keyword: "test",
            description: "Run a test",
            command: test_command,
            command_specific_flags: vec![
                CLIFlag {
                    short_flag: "o",
                    long_flag: "output",
                    description: "sets the output file",
                    argument_name: Some("file"),
                }
            ]
        },
    ];
    flags = [
        CLIFlag {
            short_flag: "v",
            long_flag: "verbose",
            description: "Enables verbose output",
            argument_name: None,
        }
    ];
}

fn test_command(runtime_flags: &Vec<CLIFlagType>) {
    let flags = runtime_flags
        .iter()
        .map(|flag| match flag {
            CLIFlagType::UnargumentedFlag(flag) => {
                format!("--{}", flag.long_flag)
            }
            CLIFlagType::ArgumentedFlag(flag, value) => {
                format!("--{} {}", flag.long_flag, value)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");

    // We provide this alongside two functions for getting arguments from argumented flags as part of flag_utils
    if flag_utils::flag_present("verbose", &runtime_flags) {
        println!("You passed the following flags: {}", flags);
    }
}
```

Output:

```text
$ cargo run -- h

Commands:

[BUILTIN]
    help/h: prints help message (you are here)
    version/v: prints tool version
    completions: prints zsh completions for compinit, add to your shell by using something like znap's fpath command

[MAIN]
    test/t: Run a test
        -o, --output: sets the output file

Flags:
    -v, --verbose: Enables verbose output

$ cargo run -- t --output output.txt -v
You passed the following flags: --output output.txt, --verbose
```
