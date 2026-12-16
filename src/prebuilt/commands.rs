use owo_colors::OwoColorize;
use crate::{CLIRuntime, prebuilt::{completions::gen_completions, help::print_help, version::print_version}};

pub fn help_and_exit(runtime: &CLIRuntime) {
    print_help(&runtime);
    std::process::exit(0);
}

pub fn version_and_exit() {
    print_version();
    std::process::exit(0);
}

pub fn completions_and_exit(runtime: &CLIRuntime) {
    println!("{}", gen_completions(&runtime));
}
