// Integration test: Full encryption/decryption cycle with verification
use std::fs;
use std::io::Write;

mod actions;
mod archive;
mod crypto;
mod error;
mod fs_mod;
mod gui;
mod navigation;
mod ui;

fn main() {
    println!("=== Full Encryption/Decryption Integration Test ===\n");

    let test_file = "test_integration.txt";
    let password = "test_secure_password_123";

    // Step 1: Create test file
    println!("Step 1: Creating test file...");
    let original_content = b"This is a test file for integration testing.\n\
                            It has multiple lines.\n\
                            And should be encrypted and decrypted correctly.\n\
                            Line 4\n\
                            Line 5\n";
    fs::write(test_file, original_content).expect("Failed to create test file");
    println!(" Test file created: {} ({} bytes)", test_file, original_content.len());

    // Step 2: Encrypt
    println!("\nStep 2: Encrypting...");
    match crypto::encrypt_file(test_file, password) {
        Ok(_) => {
            println!(\" Encryption successful\");
            let enc_file = format!(\"{}.enc\", test_file);
            let enc_size = fs::metadata(&enc_file)
                .map(|m| m.len())
                .unwrap_or(0);
            println!(\" Encrypted file created: {} ({} bytes)\", enc_file, enc_size);
        }
        Err(e) => {
            eprintln!(\" Encryption failed: {}\", e);
            return;
        }
    }

    // Step 3: Delete original
    println!("\nStep 3: Removing original file...");
    fs::remove_file(test_file).ok();
    println!(\" Original file removed\");

    // Step 4: Decrypt
    println!("\nStep 4: Decrypting...");
    let enc_file = format!(\"{}.enc\", test_file);
    match crypto::decrypt_file(&enc_file, password) {
        Ok(_) => {
            println!(\" Decryption successful\");
        }
        Err(e) => {
            eprintln!(\" Decryption failed: {}\", e);
            return;
        }
    }

    // Step 5: Verify
    println!("\nStep 5: Verifying integrity...");
    let decrypted_content = fs::read(test_file).expect(\"Failed to read decrypted file\");
    
    if decrypted_content == original_content {
        println!(\" SUCCESS: Decrypted content matches original perfectly!\");
        println!(\" All {} bytes match\", original_content.len());
    } else {
        println!(\" FAILURE: Content mismatch!\");
        println!(\"  Original: {:?}\", String::from_utf8_lossy(original_content));
        println!(\"  Decrypted: {:?}\", String::from_utf8_lossy(&decrypted_content));
    }

    // Cleanup
    let _ = fs::remove_file(test_file);
    let _ = fs::remove_file(enc_file);
    println!("\n Test files cleaned up");
}
