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
    let entropy = calc_entropy(password);
    let feedback = get_feedback(password);

    let level = if entropy < 20.0 {
        StrengthLevel::VeryWeak
    } else if entropy < 35.0 {
        StrengthLevel::Weak
    } else if entropy < 50.0 {
        StrengthLevel::Fair
    } else if entropy < 65.0 {
        StrengthLevel::Strong
    } else {
        StrengthLevel::VeryStrong
    };

    // penalty: very short passwords
    let effective = if password.len() < 6 {
        StrengthLevel::VeryWeak
    } else if password.len() < 8 && matches!(level, StrengthLevel::Fair | StrengthLevel::Strong | StrengthLevel::VeryStrong) {
        StrengthLevel::Weak
    } else {
        level
    };

    StrengthResult {
        level: effective,
        entropy,
        feedback,
    }
}

fn calc_entropy(password: &str) -> f64 {
    if password.is_empty() {
        return 0.0;
    }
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
    if pool == 0.0 {
        return 0.0;
    }

    let len_entropy = password.len() as f64 * pool.log2();

    // subtract penalty for repeated patterns
    let penalty = repetition_penalty(password);
    (len_entropy - penalty).max(0.0)
}

fn repetition_penalty(password: &str) -> f64 {
    let chars: Vec<char> = password.chars().collect();
    if chars.len() < 3 {
        return 0.0;
    }

    let mut sequences = 0usize;

    // identical chars in a row
    let mut run = 1usize;
    for w in chars.windows(2) {
        if w[0] == w[1] {
            run += 1;
        } else {
            if run >= 3 {
                sequences += run;
            }
            run = 1;
        }
    }
    if run >= 3 {
        sequences += run;
    }

    // sequential ascending/descending
    for w in chars.windows(3) {
        let a = w[0] as u8;
        let b = w[1] as u8;
        let c = w[2] as u8;
        if (a.saturating_add(1) == b && b.saturating_add(1) == c)
            || (a.saturating_sub(1) == b && b.saturating_sub(1) == c)
        {
            sequences += 3;
        }
    }

    sequences as f64 * 3.0
}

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

    let lower = password.to_lowercase();
    let common = [
        "password", "123456", "12345678", "qwerty", "abc123", "monkey",
        "letmein", "dragon", "baseball", "iloveyou", "trustno1", "hunter",
        "ranger", "master", "passwrd", "admin", "login", "welcome",
        "sunshine", "football", "shadow", "123456789", "princess",
    ];
    if common.contains(&lower.as_str()) {
        feedback.push("This is a common password — easily guessed.".into());
    }

    // character repetition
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
        // "abcd123" has sequential runs "abc" and "123" so penalty drops to VeryWeak
        let r = evaluate("abcd123");
        assert_eq!(r.level, StrengthLevel::VeryWeak);
    }

    #[test]
    fn test_strong_password() {
        // non-sequential, all char types, 16 chars
        let r = evaluate("kX9!pL2#mQ4^zR7&");
        // pool=95, entropy ~105 — no sequential runs
        assert_eq!(r.level, StrengthLevel::VeryStrong);
    }

    #[test]
    fn test_fair_password() {
        // 10 chars, lower+upper+digits, no runs
        let r = evaluate("AbcdEfgh12");
        assert_eq!(r.level, StrengthLevel::Fair);
    }

    #[test]
    fn test_very_strong_password() {
        let r = evaluate("F7#mK9!zL2^pX5&rT1@wQ4");
        assert!(r.level == StrengthLevel::VeryStrong);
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
