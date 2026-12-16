use crate::{CLIRuntime, utils::zsh_escape};

pub fn gen_completions(runtime: &CLIRuntime) -> ::std::string::String {
    let flag_args: &::std::vec::Vec<::std::string::String> = &runtime
        .flags
        .clone()
        .into_iter()
        .map(|flag| {
            let filtered_description = zsh_escape(flag.description);
            let aliases = format!(
                "(-{} --{})",
                zsh_escape(flag.short_flag),
                zsh_escape(flag.long_flag)
            );
            let option = format!(
                "{{-{},--{}}}",
                zsh_escape(flag.short_flag),
                zsh_escape(flag.long_flag)
            );

            if let Some(argument) = flag.argument_name.as_ref() {
                let argument = zsh_escape(argument);
                format!(
                    "\t'{}{}[{}]:{}:'",
                    aliases, option, filtered_description, argument
                )
            } else {
                format!("\t'{}{}[{}]'", aliases, option, filtered_description)
            }
        })
        .collect();

    let mut completion_block = flag_args
        .iter()
        .map(|i| i.to_string())
        .collect::<::std::vec::Vec<::std::string::String>>()
        .join("\n");
    if !runtime.commands.is_empty() {
        let conditional_separator = if !flag_args.is_empty() { "\n" } else { "" };
        let command_args_arr: &::std::vec::Vec<::std::string::String> = &runtime
            .commands
            .clone()
            .into_iter()
            .flat_map(|command| {
                let filtered_description = zsh_escape(command.description);
                let mut command_completions: ::std::vec::Vec<::std::string::String> =
                    vec![format!(
                        "{}\\:{}",
                        zsh_escape(command.keyword),
                        filtered_description
                    )];

                if let Some(short_keyword) = command.short_keyword {
                    command_completions.push(format!(
                        "{}\\:{}",
                        zsh_escape(short_keyword),
                        filtered_description
                    ));
                }
                command_completions
            })
            .collect();
        let command_args: ::std::string::String =
            format!("\t'*:command:(({}))'", command_args_arr.join(" "));
        completion_block.push_str(&format!("{conditional_separator}{command_args}"));
    }
    let name = env!("CARGO_PKG_NAME");
    return format!(
        "
    #compdef {name}
    local -a args
    args=(
    {completion_block}
    )

    _arguments $args
            "
    );
}
