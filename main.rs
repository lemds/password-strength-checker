use std::env;

const COMMON: [&str; 8] = [
    "password", "123456", "12345678", "qwerty", "abc123", "letmein", "admin", "iloveyou",
];

fn entropy_bits(pw: &str) -> f64 {
    let mut pool = 0u32;
    if pw.chars().any(|c| c.is_ascii_lowercase()) { pool += 26; }
    if pw.chars().any(|c| c.is_ascii_uppercase()) { pool += 26; }
    if pw.chars().any(|c| c.is_ascii_digit()) { pool += 10; }
    if pw.chars().any(|c| !c.is_ascii_alphanumeric()) { pool += 32; }
    if pool == 0 { return 0.0; }
    pw.chars().count() as f64 * (pool as f64).log2()
}

fn main() {
    let pw = match env::args().nth(1) {
        Some(p) => p,
        None => {
            eprintln!("Usage: password_strength <password>");
            std::process::exit(1);
        }
    };

    let lower = pw.to_lowercase();
    let mut tips: Vec<&str> = Vec::new();
    if pw.chars().count() < 12 { tips.push("Use at least 12 characters"); }
    if !pw.chars().any(|c| c.is_ascii_uppercase()) { tips.push("Add uppercase letters"); }
    if !pw.chars().any(|c| c.is_ascii_digit()) { tips.push("Add digits"); }
    if !pw.chars().any(|c| !c.is_ascii_alphanumeric()) { tips.push("Add symbols"); }
    let common = COMMON.iter().any(|c| lower.contains(c));
    if common { tips.push("Avoid common words like 'password' or '123456'"); }

    let bits = entropy_bits(&pw);
    let rating = if common || bits < 40.0 { "WEAK" } else if bits < 60.0 { "MEDIUM" } else if bits < 80.0 { "STRONG" } else { "VERY STRONG" };

    println!("Entropy: {:.1} bits", bits);
    println!("Rating : {}", rating);
    for t in tips { println!(" - {}", t); }
}
