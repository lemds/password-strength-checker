# Password Strength Checker (Rust)

Estimates password strength from character-pool entropy, flags common passwords and gives
improvement tips. Runs fully offline; the password is never stored or sent anywhere.

## Requirements
- Rust (stable) and Cargo

## Usage
```bash
cargo run --release -- "MyP@ssw0rd2024!"
```

## Example output
```
Entropy: 78.7 bits
Rating : STRONG
```

## Ideas to extend
- Check against a larger breached-password list (k-anonymity API)
- Detect keyboard patterns (qwerty, asdf)
