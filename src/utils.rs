pub fn zsh_escape(description: &str) -> ::std::string::String {
    description
        .replace('\\', "\\\\")
        .replace('\'', "'\\''")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace(' ', "\\ ")
        .replace(':', "\\:")
}
