# Format and Unformat Features Added

**Status**: ✓ ADDED TO MENU

## Changes Made

### 1. Menu Options Added to src/main.rs

Added two new menu items:
- Option 28: Format drive
- Option 29: Unformat drive (recovery info)

**Menu Display**:
```rust
println!("28. Format drive");
println!("29. Unformat drive (recovery info)");
```

**Menu Handling**:
```rust
"28" => actions::format_drive(),
"29" => actions::unformat_drive(),
```

### 2. Functions Added to src/actions.rs

#### format_drive()
- Prompts user for drive letter (e.g., D)
- Validates input (single letter only)
- Shows warning with confirmation prompt
- Executes Windows format command: `format D:`
- Windows-only (uses #[cfg(target_os = "windows")])
- Displays success or error message

```rust
pub fn format_drive() {
    // Prompts for drive letter
    // Validates input
    // Shows warning and asks for confirmation
    // Calls Windows format command
    // Handles errors gracefully
}
```

#### unformat_drive()
- Displays informational message
- Lists recovery options:
  1. Third-party recovery software (EaseUS, Recuva)
  2. Linux tools (testdisk, photorec)
  3. Professional data recovery services
- Explains why automated unformat is not safe

```rust
pub fn unformat_drive() {
    // Displays recovery information
    // Recommends professional tools
    // Warns about risks
}
```

## Features

### Format Drive (Option 28)

**User Flow**:
1. User selects option 28
2. System asks: "Enter drive letter to format (e.g., D):"
3. User enters drive letter
4. System validates input
5. System shows warning: "WARNING: Formatting will erase ALL data on drive D:"
6. System asks: "Are you sure? (yes/no):"
7. User must type "yes" to confirm
8. If confirmed: `format D:` command executed
9. Success or error message displayed

**Safety Features**:
- ✓ Validates single letter input
- ✓ Shows clear warning
- ✓ Requires explicit "yes" confirmation
- ✓ Windows-only (won't run on other OS)
- ✓ Error handling for command failures

### Unformat Drive (Option 29)

**User Flow**:
1. User selects option 29
2. System displays recovery information
3. Lists recommended tools and services
4. Explains why automated unformat is risky

**Why Not Automated**:
- Unformatting is complex and risky
- Different file systems require different approaches
- Data integrity concerns with automated tools
- Professional recovery services are more reliable
- Users should use proven tools like:
  - EaseUS Data Recovery Wizard
  - Recuva (by Piriform)
  - TestDisk/PhotoRec (Linux tools)

## Menu Integration

**Complete Menu**:
```
Choose an action:
1. List files
2. Copy file
3. Delete file
4. Handle error
5. Change directory
6. Search files
7. Batch delete files
8. Rename file
9. Move file
10. Batch copy files
11. Batch rename files
12. Create file
13. Create directory
14. Delete directory
15. Launch GUI
17. Archive: List contents
18. Archive: Extract
19. Archive: Create
20. Calculate file hash
21. Find duplicate files
22. Secure delete file
23. Split file
24. Join file chunks
26. Encrypt file
27. Decrypt file
28. Format drive          ← NEW
29. Unformat drive        ← NEW
25. Exit
```

## Implementation Details

### Format Drive: Windows-Only
```rust
#[cfg(target_os = "windows")]
{
    let output = std::process::Command::new("cmd")
        .args(&["/C", &format!("format {}:", drive)])
        .output();
    // Handle result
}

#[cfg(not(target_os = "windows"))]
{
    eprintln!("Format is only available on Windows.");
}
```

### Unformat Drive: Information Only
```rust
pub fn unformat_drive() {
    println!("Unformat feature requires specialized recovery tools.");
    println!("Options:");
    println!("1. Use dedicated recovery software (e.g., EaseUS, Recuva)");
    println!("2. Use Linux tools like testdisk/photorec");
    println!("3. Contact data recovery services");
}
```

## Testing

### Test Format Drive (Option 28)

**Safe Test** (on non-critical drive):
```
Select: 28
Enter drive letter to format (e.g., D): Z
WARNING: Formatting will erase ALL data on drive Z:
Are you sure? (yes/no): no
Format cancelled.
```

**With Different Responses**:
```
// Test input validation
Select: 28
Enter drive letter: ABC  → "Invalid drive letter..."

Select: 28
Enter drive letter: 123  → "Invalid drive letter..."

Select: 28
Enter drive letter: C
WARNING: ...
Are you sure? (yes/no): maybe  → "Format cancelled."
```

### Test Unformat Drive (Option 29)

**Expected Output**:
```
Select: 29
Unformat feature requires specialized recovery tools.
Options:
1. Use dedicated recovery software (e.g., EaseUS, Recuva)
2. Use Linux tools like testdisk/photorec
3. Contact data recovery services

Automated unformat is not safe to implement in a file manager.
```

## Security Considerations

### Format Drive

**✓ Safe**: Requires explicit user confirmation
- Must type "yes" to proceed (not just pressing Enter)
- Clear warning message
- Validates drive letter

**⚠ Note**: On Windows, formatting system drive (C:) will typically fail due to permissions

### Unformat Drive

**✓ Safe**: Informational only (no destructive operations)
- Does not attempt automatic recovery
- Recommends professional tools
- Explains risks

## Build Status

✓ Added to src/actions.rs
✓ Added to src/main.rs menu display
✓ Added to src/main.rs match statement
✓ Ready to compile

## Next Steps

1. Run: `cargo build`
2. Test options 28 and 29
3. Verify format confirmation works
4. Verify unformat displays recovery info

---

**Added**: 2025-12-06
**Status**: Ready for testing
