use json_strip_comments;
use serde_jsonc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json_with_comments = r#"{
        "name": "John",
        "age": 43
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_comments) {
        Ok(v) => println!("✓ Comments work: {}", v),
        Err(e) => println!("✗ Comments fail: {}", e),
    }

    let json_with_trailing = r#"{
        "name": "John",
        "age": 43,
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_trailing) {
        Ok(v) => println!("✓ Trailing commas work: {}", v),
        Err(e) => println!("✗ Trailing commas fail: {}", e),
    }

    let json_with_both = r#"{
        "name": "John",
        "age": 43,
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_both) {
        Ok(v) => println!("✓ Both work: {}", v),
        Err(e) => println!("✗ Both fail: {}", e),
    }

    let jsonc_with_trailing = r#"{
        "name": "Alice",
        "age": 30,
        "hobbies": ["reading", "swimming",],
    }"#;

    let mut data = String::from(jsonc_with_trailing);
    json_strip_comments::strip(&mut data).unwrap();

    match serde_jsonc::from_str::<serde_jsonc::Value>(&data) {
        Ok(v) => println!("✓ NEW: Trailing commas work: {}", v),
        Err(e) => println!("✗ NEW: Trailing commas fail: {}", e),
    }

    Ok(())
}
