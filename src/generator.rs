use rand::Rng;

#[derive(Debug, Clone)]
pub struct GeneratorConfig {
    pub length: usize,
    pub use_uppercase: bool,
    pub use_lowercase: bool,
    pub use_digits: bool,
    pub use_symbols: bool,
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            length: 20,
            use_uppercase: true,
            use_lowercase: true,
            use_digits: true,
            use_symbols: true,
        }
    }
}

pub fn generate(config: &GeneratorConfig) -> String {
    let mut chars = Vec::new();

    if config.use_lowercase {
        chars.extend(b'a'..=b'z');
    }
    if config.use_uppercase {
        chars.extend(b'A'..=b'Z');
    }
    if config.use_digits {
        chars.extend(b'0'..=b'9');
    }
    if config.use_symbols {
        chars.extend(b"!@#$%^&*()_+-=[]{}|;:,.<>?".iter().copied());
    }

    if chars.is_empty() {
        chars.extend(b'a'..=b'z');
    }

    let mut rng = rand::thread_rng();
    (0..config.length)
        .map(|_| {
            let idx = rng.gen_range(0..chars.len());
            chars[idx] as char
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generates_correct_length() {
        let config = GeneratorConfig {
            length: 16,
            ..Default::default()
        };
        let password = generate(&config);
        assert_eq!(password.len(), 16);
    }

    #[test]
    fn test_generates_varied_passwords() {
        let config = GeneratorConfig::default();
        let p1 = generate(&config);
        let p2 = generate(&config);
        assert_ne!(p1, p2);
    }

    #[test]
    fn test_only_lowercase() {
        let config = GeneratorConfig {
            length: 50,
            use_uppercase: false,
            use_digits: false,
            use_symbols: false,
            ..Default::default()
        };
        let password = generate(&config);
        assert!(password.chars().all(|c| c.is_ascii_lowercase()));
    }

    #[test]
    fn test_contains_all_char_types() {
        let config = GeneratorConfig::default();
        let password = generate(&config);
        assert!(password.chars().any(|c| c.is_ascii_lowercase()));
        assert!(password.chars().any(|c| c.is_ascii_uppercase()));
        assert!(password.chars().any(|c| c.is_ascii_digit()));
        assert!(password.chars().any(|c| !c.is_alphanumeric()));
    }
}
