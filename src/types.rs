#[derive(Clone)]
pub enum CLIFlagType {
    UnargumentedFlag(CLIFlag),
    ArgumentedFlag(CLIFlag, ::std::string::String),
}

#[derive(Clone)]
pub struct CLIFlag {
    pub short_flag: &'static str,
    pub long_flag: &'static str,
    pub description: &'static str,
    pub argument_name: Option<&'static str>,
}

#[derive(Clone)]
pub struct CLICommand {
    pub short_keyword: Option<&'static str>,
    pub keyword: &'static str,
    pub description: &'static str,
    pub command: fn(runtime_flags: &::std::vec::Vec<CLIFlagType>),
}

#[derive(Clone)]
pub struct CLIRuntime {
    pub commands: ::std::vec::Vec<CLICommand>,
    pub flags: ::std::vec::Vec<CLIFlag>,
    pub default_command: ::std::option::Option<fn(runtime_flags: &::std::vec::Vec<CLIFlagType>)>,
}
