// Secure crypto module: Argon2 KDF + AES-256-GCM AEAD
// File format (binary):
// [8 bytes magic b"RFMENC02"][16 bytes salt][12 bytes nonce][ciphertext+tag...]
use std::fs;
use aes_gcm::{Aes256Gcm, Nonce};
use aes_gcm::aead::{Aead, KeyInit};
use argon2::Argon2;
use rand::RngCore;
use rand::rngs::OsRng;
use rpassword::read_password;

const MAGIC: &[u8; 8] = b"RFMENC02";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12; // AES-GCM uses 12-byte nonces

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let argon = Argon2::default();
    let mut key = [0u8; 32];
    argon
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| format!("KDF failed: {}", e))?;
    Ok(key)
}

pub fn encrypt_file(file_path: &str, password: &str) -> Result<(), String> {
    let plaintext = fs::read(file_path).map_err(|e| format!("Failed to read file: {}", e))?;

    // Generate salt and derive key
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    let key = derive_key(password, &salt)?;

    // Create cipher and nonce
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Cipher init failed: {:?}", e))?;
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|e| format!("Encryption failed: {:?}", e))?;

    // Write output: magic|salt|nonce|ciphertext
    let mut out = Vec::with_capacity(MAGIC.len() + SALT_LEN + NONCE_LEN + ciphertext.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);

    let output_path = format!("{}.enc", file_path);
    fs::write(&output_path, out).map_err(|e| format!("Failed to write file: {}", e))?;
    println!("Encrypted -> {}", output_path);
    Ok(())
}

pub fn decrypt_file(file_path: &str, password: &str) -> Result<(), String> {
    let data = fs::read(file_path).map_err(|e| format!("Failed to read file: {}", e))?;

    // Verify magic and extract components
    if data.len() < MAGIC.len() + SALT_LEN + NONCE_LEN {
        return Err("File too short or corrupted".to_string());
    }
    if &data[..MAGIC.len()] != MAGIC {
        return Err("Invalid file format or already decrypted".to_string());
    }

    let salt = &data[MAGIC.len()..MAGIC.len() + SALT_LEN];
    let nonce_bytes = &data[MAGIC.len() + SALT_LEN..MAGIC.len() + SALT_LEN + NONCE_LEN];
    let ciphertext = &data[MAGIC.len() + SALT_LEN + NONCE_LEN..];

    let key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| format!("Cipher init failed: {:?}", e))?;
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| "Decryption failed (wrong password or corrupted file)".to_string())?;

    // Determine output path
    let output_path = if file_path.ends_with(".enc") {
        file_path.strip_suffix(".enc").unwrap().to_string()
    } else {
        format!("{}.dec", file_path)
    };

    fs::write(&output_path, plaintext).map_err(|e| format!("Failed to write file: {}", e))?;
    println!("Decrypted -> {}", output_path);
    Ok(())
}

pub fn encrypt_file_interactive() {
    use std::io::{self, Write};
    print!("File to encrypt: ");
    io::stdout().flush().ok();
    let mut path = String::new();
    io::stdin().read_line(&mut path).ok();
    let path = path.trim();

    if path.is_empty() {
        eprintln!("No file specified.");
        return;
    }

    println!("Enter password (hidden):");
    let password = match read_password() {
        Ok(pw) => pw,
        Err(e) => {
            eprintln!("Failed to read password: {}", e);
            return;
        }
    };

    match encrypt_file(path, &password) {
        Ok(_) => println!("Encryption successful."),
        Err(e) => eprintln!("Encrypt error: {}", e),
    }
}

pub fn decrypt_file_interactive() {
    use std::io::{self, Write};
    print!("File to decrypt: ");
    io::stdout().flush().ok();
    let mut path = String::new();
    io::stdin().read_line(&mut path).ok();
    let path = path.trim();

    if path.is_empty() {
        eprintln!("No file specified.");
        return;
    }

    println!("Enter password (hidden):");
    let password = match read_password() {
        Ok(pw) => pw,
        Err(e) => {
            eprintln!("Failed to read password: {}", e);
            return;
        }
    };

    match decrypt_file(path, &password) {
        Ok(_) => println!("Decryption successful."),
        Err(e) => eprintln!("Decrypt error: {}", e),
    }
}

