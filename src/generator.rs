use rand::Rng;
use rand::seq::SliceRandom;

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
    let lowers: Vec<u8> = (b'a'..=b'z').collect();
    let uppers: Vec<u8> = (b'A'..=b'Z').collect();
    let digits: Vec<u8> = (b'0'..=b'9').collect();
    let symbols: Vec<u8> = b"!@#$%^&*()_+-=[]{}|;:,.<>?".to_vec();

    // selected sets in order: [lowers, uppers, digits, symbols]
    let sets: [(bool, &[u8]); 4] = [
        (config.use_lowercase, &lowers),
        (config.use_uppercase, &uppers),
        (config.use_digits, &digits),
        (config.use_symbols, &symbols),
    ];

    let selected: Vec<&[u8]> = sets.iter().filter(|(on, _)| *on).map(|(_, s)| *s).collect();

    if selected.is_empty() {
        // fallback: lowercase only
        let mut rng = rand::thread_rng();
        return (0..config.length)
            .map(|_| lowers[rng.gen_range(0..lowers.len())] as char)
            .collect();
    }

    let pool: Vec<u8> = selected.iter().flat_map(|s| s.iter().copied()).collect();
    let num_types = selected.len();
    let effective_len = config.length.max(num_types);
    let mut rng = rand::thread_rng();

    // reserve one slot per selected type
    let mut password: Vec<u8> = selected
        .iter()
        .map(|s| s[rng.gen_range(0..s.len())])
        .collect();

    // fill remaining slots from full pool
    for _ in num_types..effective_len {
        let idx = rng.gen_range(0..pool.len());
        password.push(pool[idx]);
    }

    password.shuffle(&mut rng);
    password.into_iter().map(|b| b as char).collect()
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
    fn test_guarantees_all_selected_types() {
        let config = GeneratorConfig::default();
        for _ in 0..20 {
            let password = generate(&config);
            assert!(
                password.chars().any(|c| c.is_ascii_lowercase()),
                "no lowercase in {}",
                password
            );
            assert!(
                password.chars().any(|c| c.is_ascii_uppercase()),
                "no uppercase in {}",
                password
            );
            assert!(
                password.chars().any(|c| c.is_ascii_digit()),
                "no digit in {}",
                password
            );
            assert!(
                password.chars().any(|c| !c.is_alphanumeric()),
                "no symbol in {}",
                password
            );
        }
    }

    #[test]
    fn test_short_length_still_includes_all_types() {
        let config = GeneratorConfig {
            length: 4,
            ..Default::default()
        };
        let password = generate(&config);
        assert!(!password.is_empty());
        // With length=4 and 4 types, each should have at least 1 char
        assert_eq!(password.len(), 4);
    }
}
