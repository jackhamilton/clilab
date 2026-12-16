#[derive(Clone)]
pub enum CLIFlagType {
    UnargumentedFlag(CLIFlag),
    ArgumentedFlag(CLIFlag, String),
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
    pub command: fn(runtime_flags: &Vec<CLIFlagType>),
    pub command_specific_flags: Vec<CLIFlag>
}

#[derive(Clone)]
pub struct CLIRuntime {
    pub commands: Vec<CLICommand>,
    pub flags: Vec<CLIFlag>,
    pub default_command: Option<fn(runtime_flags: &Vec<CLIFlagType>)>,
}
