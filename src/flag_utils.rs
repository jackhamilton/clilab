use crate::CLIFlagType;

/// A flag can be passed multiple times. Gives all arguments for a given flag
pub fn get_arguments_for_flags_matching(flag_long: &str, flags: &Vec<CLIFlagType>) -> Vec<String> {
	flags
		.iter()
		.flat_map(|item| match item {
			CLIFlagType::ArgumentedFlag(flag, arg) if flag.long_flag == flag_long => {
				Some(arg.clone())
			}
			_ => None,
		})
		.collect()
}

/// If your flag should only be passed once, use this instead to just return the first
pub fn get_argument_for_first_flag_matching(flag_long: &str, flags: &Vec<CLIFlagType>) -> Option<String> {
	flags.iter().find_map(|item| match item {
		CLIFlagType::ArgumentedFlag(flag, arg) if flag.long_flag == flag_long => Some(arg.clone()),
		_ => None,
	})
}

/// For non-argumented flag checks
pub fn flag_present(flag_long: &str, flags: &Vec<CLIFlagType>) -> bool {
	flags.iter().any(
		|item| matches!(item, CLIFlagType::UnargumentedFlag(flag) if flag.long_flag == flag_long),
	)
}
