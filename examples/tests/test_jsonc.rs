use serde_jsonc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Test 1: Comments only
    let json_with_comments = r#"{
        "name": "John", // comment
        "age": 43
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_comments) {
        Ok(v) => println!("✓ Comments work: {}", v),
        Err(e) => println!("✗ Comments fail: {}", e),
    }

    // Test 2: Trailing commas only
    let json_with_trailing = r#"{
        "name": "John",
        "age": 43,
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_trailing) {
        Ok(v) => println!("✓ Trailing commas work: {}", v),
        Err(e) => println!("✗ Trailing commas fail: {}", e),
    }

    // Test 3: Both comments and trailing commas
    let json_with_both = r#"{
        "name": "John", // comment
        "age": 43,
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_with_both) {
        Ok(v) => println!("✓ Both work: {}", v),
        Err(e) => println!("✗ Both fail: {}", e),
    }

    // Test 4: Array with trailing comma
    let json_array_trailing = r#"{
        "items": [1, 2, 3,]
    }"#;

    match serde_jsonc::from_str::<serde_jsonc::Value>(json_array_trailing) {
        Ok(v) => println!("✓ Array trailing commas work: {}", v),
        Err(e) => println!("✗ Array trailing commas fail: {}", e),
    }

    Ok(())
}
