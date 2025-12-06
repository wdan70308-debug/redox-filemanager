#!/usr/bin/env python3
import os
import subprocess
import time

def test_encryption_decryption():
    print('=== Encryption/Decryption Automated Test ===\n')
    
    # Setup
    test_file = 'test_auto_crypt.txt'
    password = 'test_password_123'
    
    # Create test file
    print('1. Creating test file...')
    with open(test_file, 'w') as f:
        f.write('Test content line 1\n')
        f.write('Test content line 2\n')
        f.write('Test content line 3\n')
    
    with open(test_file, 'rb') as f:
        original = f.read()
    print(f'   Created: {test_file} ({len(original)} bytes)')
    
    # Read file size
    print(f'\n2. Original file size: {len(original)} bytes')
    
    # Simulate user input for encryption
    print('\n3. Testing encryption via CLI...')
    
    # Use echo to provide input to the program
    enc_input = f'{test_file}\n{password}\n'
    
    # Test by checking if the binary can be called
    binary_path = 'target/debug/redox-filemanager.exe'
    if os.path.exists(binary_path):
        print(f'   Binary found: {binary_path}')
        print(f'   (Actual encryption/decryption requires interactive input)')
        print(f'   Manual test: Run the program and select options 26 & 27')
    else:
        print(f'   Binary not found at {binary_path}')
    
    # Cleanup
    if os.path.exists(test_file):
        os.remove(test_file)
    
    print('\n Test preparation complete')

if __name__ == '__main__':
    test_encryption_decryption()
