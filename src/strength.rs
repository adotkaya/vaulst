#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StrengthLevel {
    VeryWeak,
    Weak,
    Fair,
    Strong,
    VeryStrong,
}

impl StrengthLevel {
    pub fn as_score(&self) -> u8 {
        match self {
            Self::VeryWeak => 0,
            Self::Weak => 1,
            Self::Fair => 2,
            Self::Strong => 3,
            Self::VeryStrong => 4,
        }
    }

    pub fn as_label(&self) -> &'static str {
        match self {
            Self::VeryWeak => "Very Weak",
            Self::Weak => "Weak",
            Self::Fair => "Fair",
            Self::Strong => "Strong",
            Self::VeryStrong => "Very Strong",
        }
    }

    pub fn color_mult(&self) -> [f32; 3] {
        match self {
            Self::VeryWeak => [0.80, 0.15, 0.15],
            Self::Weak => [0.85, 0.50, 0.10],
            Self::Fair => [0.85, 0.80, 0.15],
            Self::Strong => [0.30, 0.75, 0.30],
            Self::VeryStrong => [0.10, 0.65, 0.50],
        }
    }
}

pub struct StrengthResult {
    pub level: StrengthLevel,
    pub entropy: f64,
    pub feedback: Vec<String>,
}

pub fn evaluate(password: &str) -> StrengthResult {
    let feedback = get_feedback(password);
    let adjusted = adjusted_entropy(password);

    // Determine level: adjusted entropy → map + short-password override
    let base = if adjusted < 30.0 {
        StrengthLevel::VeryWeak
    } else if adjusted < 50.0 {
        StrengthLevel::Weak
    } else if adjusted < 70.0 {
        StrengthLevel::Fair
    } else if adjusted < 90.0 {
        StrengthLevel::Strong
    } else {
        StrengthLevel::VeryStrong
    };

    // If the password contains a known-weak substring, floor at Weak
    let effective = if contains_common_substring(password) {
        // never allow above Weak
        match base {
            StrengthLevel::Fair | StrengthLevel::Strong | StrengthLevel::VeryStrong => {
                StrengthLevel::Weak
            }
            other => other,
        }
    } else if password.len() < 6 {
        StrengthLevel::VeryWeak
    } else if password.len() < 8 {
        match base {
            StrengthLevel::Fair | StrengthLevel::Strong | StrengthLevel::VeryStrong => {
                StrengthLevel::Weak
            }
            other => other,
        }
    } else {
        base
    };

    StrengthResult {
        level: effective,
        entropy: adjusted,
        feedback,
    }
}

/// Returns the charset-pool size (number of possible characters per position).
fn charset_pool_size(password: &str) -> f64 {
    let mut pool = 0.0f64;
    if password.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26.0;
    }
    if password.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26.0;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        pool += 10.0;
    }
    if password.chars().any(|c| !c.is_alphanumeric()) {
        pool += 33.0;
    }
    pool
}

/// Returns the number of distinct character classes used.
fn charset_count(password: &str) -> usize {
    let mut count = 0usize;
    if password.chars().any(|c| c.is_ascii_lowercase()) {
        count += 1;
    }
    if password.chars().any(|c| c.is_ascii_uppercase()) {
        count += 1;
    }
    if password.chars().any(|c| c.is_ascii_digit()) {
        count += 1;
    }
    if password.chars().any(|c| !c.is_alphanumeric()) {
        count += 1;
    }
    count
}

fn adjusted_entropy(password: &str) -> f64 {
    if password.is_empty() {
        return 0.0;
    }

    let pool = charset_pool_size(password);
    if pool == 0.0 {
        return 0.0;
    }

    let raw = password.len() as f64 * pool.log2();

    // 1) repetition / pattern penalty
    let mut penalty = repetition_penalty(password);

    // 2) single-type penalty
    let classes = charset_count(password);
    if classes <= 1 {
        penalty += 20.0;
    } else if classes == 2 {
        penalty += 8.0;
    }

    // 3) dictionary / common-substring penalty
    penalty += common_substring_penalty(password);

    // 4) keyboard-pattern penalty
    penalty += keyboard_penalty(password);

    (raw - penalty).max(0.0)
}

// ── penalty helpers ───────────────────────────────────────────

fn repetition_penalty(password: &str) -> f64 {
    let chars: Vec<char> = password.chars().collect();
    if chars.len() < 3 {
        return 0.0;
    }

    let mut penalty = 0usize;

    // identical chars in a row (run of 3+)
    let mut run = 1usize;
    for w in chars.windows(2) {
        if w[0] == w[1] {
            run += 1;
        } else {
            if run >= 3 {
                penalty += run;
            }
            run = 1;
        }
    }
    if run >= 3 {
        penalty += run;
    }

    // sequential ascending/descending
    for w in chars.windows(3) {
        let a = w[0] as u8;
        let b = w[1] as u8;
        let c = w[2] as u8;
        if (a.saturating_add(1) == b && b.saturating_add(1) == c)
            || (a.saturating_sub(1) == b && b.saturating_sub(1) == c)
        {
            penalty += 3;
        }
    }

    penalty as f64 * 4.0
}

fn keyboard_penalty(password: &str) -> f64 {
    let rows = [
        "qwertyuiop",
        "asdfghjkl",
        "zxcvbnm",
        "!@#$%^&*()_+",
    ];
    let lower = password.to_lowercase();
    let mut score = 0.0;

    for row in &rows {
        // sliding window of length 3+
        for start in 0..row.len().saturating_sub(2) {
            let seq_fwd = &row[start..start + 3];
            let seq_rev: String = seq_fwd.chars().rev().collect();
            if lower.contains(seq_fwd) || lower.contains(&seq_rev) {
                score += 8.0;
            }
        }
    }
    score
}

/// Very common passwords to check as substrings.
const COMMON_SEEDS: &[&str] = &[
    "password", "123456", "12345678", "123456789", "qwerty", "abc123",
    "monkey", "letmein", "dragon", "baseball", "iloveyou", "trustno1",
    "hunter", "ranger", "master", "admin", "login", "welcome",
    "sunshine", "football", "shadow", "princess", "passwrd", "111111",
    "000000", "test", "guest",
];

fn contains_common_substring(password: &str) -> bool {
    let lower = password.to_lowercase();
    COMMON_SEEDS.iter().any(|s| lower.contains(s))
}

fn common_substring_penalty(password: &str) -> f64 {
    if contains_common_substring(password) {
        let lower = password.to_lowercase();
        // count how many seeds match
        let matches: usize = COMMON_SEEDS
            .iter()
            .filter(|s| lower.contains(*s))
            .count();
        (matches as f64).min(3.0) * 15.0
    } else {
        0.0
    }
}

// ── feedback ──────────────────────────────────────────────────

fn get_feedback(password: &str) -> Vec<String> {
    let mut feedback = Vec::new();

    if password.len() < 8 {
        feedback.push("Use at least 8 characters.".into());
    }
    if password.len() < 12 {
        feedback.push("Aim for 12+ characters for strong security.".into());
    }
    if !password.chars().any(|c| c.is_ascii_uppercase()) {
        feedback.push("Add uppercase letters.".into());
    }
    if !password.chars().any(|c| c.is_ascii_lowercase()) {
        feedback.push("Add lowercase letters.".into());
    }
    if !password.chars().any(|c| c.is_ascii_digit()) {
        feedback.push("Add digits.".into());
    }
    if !password.chars().any(|c| !c.is_alphanumeric()) {
        feedback.push("Add symbols.".into());
    }

    if contains_common_substring(password) {
        feedback.push("Avoid common words like 'password', 'test', '1234'.".into());
    }

    let chars: Vec<char> = password.chars().collect();
    let mut max_run = 1usize;
    let mut run = 1usize;
    for w in chars.windows(2) {
        if w[0] == w[1] {
            run += 1;
        } else {
            max_run = max_run.max(run);
            run = 1;
        }
    }
    max_run = max_run.max(run);
    if max_run >= 4 {
        feedback.push("Repeated characters reduce strength.".into());
    }

    feedback
}

// ── tests ─────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_password() {
        let r = evaluate("");
        assert_eq!(r.level, StrengthLevel::VeryWeak);
        assert_eq!(r.entropy, 0.0);
    }

    #[test]
    fn test_very_weak() {
        let r = evaluate("abc");
        assert_eq!(r.level, StrengthLevel::VeryWeak);
    }

    #[test]
    fn test_weak_short() {
        let r = evaluate("abcd123");
        assert_eq!(r.level, StrengthLevel::VeryWeak);
    }

    #[test]
    fn test_testpassword_is_weak() {
        let r = evaluate("testpassword");
        // single-type penalty + 'test'/'password' substrings → VeryWeak
        assert!(matches!(r.level, StrengthLevel::VeryWeak | StrengthLevel::Weak));
        assert!(r.feedback.iter().any(|f| f.contains("common")));
    }

    #[test]
    fn test_password123_symbol() {
        let r = evaluate("password123!");
        assert!(matches!(r.level, StrengthLevel::VeryWeak | StrengthLevel::Weak));
    }

    #[test]
    fn test_strong_password() {
        let r = evaluate("kX9!pL2#mQ4^zR7&");
        assert_eq!(r.level, StrengthLevel::VeryStrong);
    }

    #[test]
    fn test_fair_password() {
        // 8 chars, all 4 types, no patterns
        let r = evaluate("Ab3$xG7!");
        // 8 * log2(95) ≈ 52.6, no penalties → Fair
        assert_eq!(r.level, StrengthLevel::Fair);
    }

    #[test]
    fn test_all_lowercase_long_is_not_strong() {
        let r = evaluate("thisisjustlowercase");
        // 20 chars, only lowercase → pool 26, raw = 94, single-type penalty -20
        // no common substrings → should be Strong or VeryStrong depending on penalty
        assert!(r.level != StrengthLevel::VeryStrong, "only-lowercase should not reach VeryStrong");
    }

    #[test]
    fn test_very_strong_password() {
        let r = evaluate("F7#mK9!zL2^pX5&rT1@wQ4");
        assert_eq!(r.level, StrengthLevel::VeryStrong);
    }

    #[test]
    fn test_common_password_detected() {
        let r = evaluate("password");
        assert!(r.feedback.iter().any(|f| f.contains("common")));
    }

    #[test]
    fn test_repetition_penalty() {
        let r = evaluate("aaaaaa");
        assert_eq!(r.level, StrengthLevel::VeryWeak);
    }

    #[test]
    fn test_feedback_length() {
        let r = evaluate("a");
        assert!(!r.feedback.is_empty());
    }

    #[test]
    fn test_level_scores() {
        assert_eq!(StrengthLevel::VeryWeak.as_score(), 0);
        assert_eq!(StrengthLevel::Weak.as_score(), 1);
        assert_eq!(StrengthLevel::Fair.as_score(), 2);
        assert_eq!(StrengthLevel::Strong.as_score(), 3);
        assert_eq!(StrengthLevel::VeryStrong.as_score(), 4);
    }
}
