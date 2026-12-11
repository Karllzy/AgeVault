//! Passphrase helpers: a strength estimate for the meter and random suggestions.

/// Rough strength from 0 (weak) to 3 (strong), based on length and the
/// character classes used. Good enough to nudge, not a security audit.
pub fn strength(pass: &str) -> Option<usize> {
    if pass.is_empty() {
        return None;
    }
    let mut pool = 0u32;
    if pass.chars().any(|c| c.is_ascii_lowercase()) {
        pool += 26;
    }
    if pass.chars().any(|c| c.is_ascii_uppercase()) {
        pool += 26;
    }
    if pass.chars().any(|c| c.is_ascii_digit()) {
        pool += 10;
    }
    if pass.chars().any(|c| c.is_ascii_punctuation() || c == ' ') {
        pool += 33;
    }
    if !pass.is_ascii() {
        pool += 100;
    }
    let bits = pass.chars().count() as f64 * f64::from(pool.max(1)).log2();
    Some(match bits {
        b if b < 40. => 0,
        b if b < 60. => 1,
        b if b < 80. => 2,
        _ => 3,
    })
}

/// A random passphrase in the style `kq7mz-r4tpw-8hbnx-v2cfa` (about 99 bits).
pub fn suggest_passphrase() -> String {
    const ALPHABET: &[u8] = b"abcdefghjkmnpqrstuvwxyz23456789";
    let mut out = String::with_capacity(23);
    let mut buf = [0u8; 64];
    let mut i = buf.len();
    let mut n = 0;
    while n < 20 {
        if i == buf.len() {
            getrandom::fill(&mut buf).expect("system random number generator");
            i = 0;
        }
        let b = buf[i];
        i += 1;
        // Reject the top of the byte range so every character is equally likely.
        if usize::from(b) >= 256 - 256 % ALPHABET.len() {
            continue;
        }
        if n > 0 && n % 5 == 0 {
            out.push('-');
        }
        out.push(ALPHABET[usize::from(b) % ALPHABET.len()] as char);
        n += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_passphrases_are_strong_and_distinct() {
        let a = suggest_passphrase();
        let b = suggest_passphrase();
        assert_eq!(a.len(), 23);
        assert_ne!(a, b);
        assert_eq!(strength(&a), Some(3));
        assert_eq!(strength("abc"), Some(0));
        assert_eq!(strength(""), None);
    }
}
