use proc_macro::TokenStream;
use quote::quote;
use syn::{
    ExprArray, Ident, Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

struct MacroInput {
    default_ident: Option<Ident>,
    commands: ExprArray,
    flags: ExprArray,
}

impl Parse for MacroInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let look = input.lookahead1();
        let default_ident = if look.peek(Token![default]) {
            let _: Token![default] = input.parse()?;
            input.parse::<Token![=]>()?;
            let ident = input.parse()?;
            input.parse::<Token![;]>()?;
            Some(ident)
        } else {
            None
        };

        let commands_name = input.parse::<Ident>()?;
        if commands_name.to_string() != "commands" {
            return Err(syn::Error::new(
                commands_name.span(),
                "expected `commands = [...]`",
            ));
        }
        input.parse::<Token![=]>()?;
        let commands = input.parse::<ExprArray>()?;
        input.parse::<Token![;]>()?;

        let flags_name = input.parse::<Ident>()?;
        if flags_name.to_string() != "flags" {
            return Err(syn::Error::new(
                flags_name.span(),
                "expected `flags = [...]`",
            ));
        }
        input.parse::<Token![=]>()?;
        let flags = input.parse::<ExprArray>()?;
        input.parse::<Token![;]>()?;
        Ok(Self {
            default_ident,
            commands,
            flags,
        })
    }
}

pub fn cli_builder_impl(input: TokenStream) -> TokenStream {
    let MacroInput {
        default_ident,
        commands,
        flags,
    } = parse_macro_input!(input as MacroInput);

    let commands = commands.elems.iter();
    let flags = flags.elems.iter();
    let default_ident = default_ident
        .map(|id| quote! { Some(#id) })
        .unwrap_or_else(|| quote! { Some(help) });

    let expanded = quote! {
    pub mod cli {
        use super::*;

        pub fn build_runtime() -> CLIRuntime {
            CLIRuntime {
                commands: ::std::vec![
                    CLICommand {
                        short_keyword: Some("h"),
                        keyword: "help",
                        description: "prints help message (you are here)",
                        command: |_| prebuilt::help_and_exit(&cli::build_runtime(), 0),
                        command_specific_flags: vec![]
                    },
                    CLICommand {
                        short_keyword: Some("v"),
                        keyword: "version",
                        description: "prints tool version",
                        command: |_| prebuilt::version_and_exit(),
                        command_specific_flags: vec![]
                    },
                    CLICommand {
                        short_keyword: None,
                        keyword: "completions",
                        description: "prints zsh completions for compinit, add to your shell by using something like znap's fpath command",
                        command: |_| prebuilt::completions_and_exit(&cli::build_runtime()),
                        command_specific_flags: vec![]
                    },
                    #(#commands ,)*
                ],
                flags: ::std::vec![
                    #(#flags ,)*
                ],
                default_command: #default_ident,
            }
        }
    }

    fn main() {
        let runtime = cli::build_runtime();
        prebuilt::main_hook(&runtime);
    }
            };

    expanded.into()
}
