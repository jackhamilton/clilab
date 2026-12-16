//! Everything in this file is exposed, everything else in the module except main_hook is module private
use crate::{CLIRuntime, prebuilt::{completions::gen_completions, help::print_help, version::print_version}};

pub fn help_and_exit(runtime: &CLIRuntime, status: i32) {
    print_help(&runtime);
    std::process::exit(status);
}

pub fn version_and_exit() {
    print_version();
    std::process::exit(0);
}

pub fn completions_and_exit(runtime: &CLIRuntime) {
    println!("{}", gen_completions(&runtime));
    std::process::exit(0);
}
