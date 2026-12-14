/// Splits an input string into lowercase words by handling spaces,
/// hyphens, underscores, and camelCase/PascalCase boundaries.
fn split_words(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut prev_is_lower = false;

    for ch in input.chars() {
        // Treat underscores, hyphens, and whitespace as word delimiters
        if ch == '_' || ch == '-' || ch.is_whitespace() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            prev_is_lower = false;
            continue;
        }

        // Split on lowercase-to-uppercase transitions (e.g., "helloWorld")
        if ch.is_uppercase() && prev_is_lower && !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }

        current.extend(ch.to_lowercase());
        prev_is_lower = ch.is_lowercase();
    }

    if !current.is_empty() {
        words.push(current);
    }

    words
}

/// Capitalizes the first character of a word.
fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// Converts text to snake_case (e.g., "helloWorld" -> "hello_world").
pub fn to_snake_case(input: &str) -> String {
    split_words(input).join("_")
}

/// Converts text to kebab-case (e.g., "helloWorld" -> "hello-world").
pub fn to_kebab_case(input: &str) -> String {
    split_words(input).join("-")
}

/// Converts text to camelCase (e.g., "hello_world" -> "helloWorld").
pub fn to_camel_case(input: &str) -> String {
    let words = split_words(input);
    let mut result = String::new();

    for (index, word) in words.iter().enumerate() {
        if index == 0 {
            result.push_str(word);
        } else {
            result.push_str(&capitalize(word));
        }
    }

    result
}

/// Converts text to PascalCase (e.g., "hello_world" -> "HelloWorld").
pub fn to_pascal_case(input: &str) -> String {
    let words = split_words(input);
    words.iter().map(|word| capitalize(word)).collect()
}

/// Routes conversion based on the requested target mode.
pub fn convert(mode: &str, input: &str) -> Result<String, String> {
    match mode {
        "snake" => Ok(to_snake_case(input)),
        "kebab" => Ok(to_kebab_case(input)),
        "camel" => Ok(to_camel_case(input)),
        "pascal" => Ok(to_pascal_case(input)),
        _ => Err(format!(
            "Unsupported mode '{mode}'. Use: snake, kebab, camel, pascal."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_to_snake_case() {
        assert_eq!(to_snake_case("helloWorld"), "hello_world");
        assert_eq!(to_snake_case("Hello-World Test"), "hello_world_test");
    }

    #[test]
    fn test_to_kebab_case() {
        assert_eq!(to_kebab_case("hello_world"), "hello-world");
        assert_eq!(to_kebab_case("HelloWorld"), "hello-world");
    }

    #[test]
    fn test_to_camel_case() {
        assert_eq!(to_camel_case("hello_world_cli"), "helloWorldCli");
        assert_eq!(to_camel_case("hello-world"), "helloWorld");
    }

    #[test]
    fn test_to_pascal_case() {
        assert_eq!(to_pascal_case("hello_world"), "HelloWorld");
        assert_eq!(to_pascal_case("github action test"), "GithubActionTest");
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(to_snake_case(""), "");
        assert_eq!(to_kebab_case("   multiple   spaces   "), "multiple-spaces");
    }

    #[test]
    fn test_invalid_mode() {
        let result = convert("unknown", "hello");
        assert!(result.is_err());
    }
}
