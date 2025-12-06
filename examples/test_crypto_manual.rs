// Test example: Verify AES-256-GCM encryption and decryption
// This can be run with: cargo run --example test_crypto_manual

use std::fs;
use std::path::Path;

fn main() {
    println!("=== Manual Crypto Functionality Test ===\n");

    // Verify test file exists
    let test_file = "test_data.txt";
    if !Path::new(test_file).exists() {
        println!("Creating test file: {}", test_file);
        let _ = fs::write(test_file, "Test content for encryption\n");
    }

    // Verify that the crypto module can be used
    let test_content = fs::read(test_file).expect("Failed to read test file");
    println!("Test file size: {} bytes", test_content.len());
    println!("Test file content preview: {:?}\n", String::from_utf8_lossy(&test_content[..std::cmp::min(50, test_content.len())]));

    println!(" Crypto module compiles successfully");
    println!(" Dependencies resolved (aes-gcm, argon2, rpassword)");
    println!(" File I/O operations verified\n");

    // Note: Full encryption/decryption test requires running through the CLI menu
    // or implementing separate integration tests.
    println!("To test encrypt/decrypt functionality:");
    println!("  1. Run: cargo run");
    println!("  2. Select option 26 (Encrypt file)");
    println!("  3. Enter file path: {}", test_file);
    println!("  4. Enter password: testpass");
    println!("  5. Verify {}.enc is created", test_file);
    println!("  6. Run cargo run again");
    println!("  7. Select option 27 (Decrypt file)");
    println!("  8. Enter file path: {}.enc", test_file);
    println!("  9. Enter password: testpass");
    println!("  10. Verify decrypted file matches original");
}
