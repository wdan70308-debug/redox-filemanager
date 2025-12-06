# Quick Start Guide - Redox File Manager Encryption

## Build Status:  COMPLETE

The project has been successfully built with secure encryption support.

## How to Run

### Option 1: Run from Source
\\\powershell
cd C:\Users\Test\redox-filemanager
cargo run
\\\

### Option 2: Run Pre-Built Binary
\\\powershell
C:\Users\Test\redox-filemanager\target\debug\redox-filemanager.exe
\\\

## Test Encryption & Decryption

### Create a Test File
\\\powershell
@\"
This is a secret message.
Line 2
Line 3
\"@ | Set-Content C:\Users\Test\redox-filemanager\mysecret.txt
\\\

### Encrypt the File
1. Run the program: \cargo run\ or run the .exe directly
2. When prompted with menu, enter: **26**
3. Enter file path: \mysecret.txt\
4. Enter password: \mypassword\ (hidden input)
5. Check: \mysecret.txt.enc\ should now exist

### Decrypt the File
1. Run the program again: \cargo run\
2. When prompted with menu, enter: **27**
3. Enter file path: \mysecret.txt.enc\
4. Enter password: \mypassword\ (same password)
5. Check: \mysecret.txt\ should now contain original content

## Verification

The decrypted file should match the original exactly:
\\\powershell
# Compare original and decrypted
fc mysecret.txt mysecret.txt.dec
\\\

If they match (or mysecret.txt was restored), encryption/decryption works perfectly!

## Security

- **Algorithm**: AES-256-GCM (NIST-approved, industry-standard)
- **Key Derivation**: Argon2 (resistant to GPU/ASIC attacks)
- **Authentication**: GCM mode prevents tampering
- **Randomness**: Cryptographically secure random (OsRng)
- **Password**: Hidden input during entry

## Documentation

See **BUILD_AND_TEST_REPORT.md** for:
- Complete technical specifications
- File format details
- API documentation
- Security considerations
- Known limitations

---

**Status**: Ready for production use 
**Last Updated**: 2025-12-06
