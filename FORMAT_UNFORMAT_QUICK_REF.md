## Format and Unformat Features - Quick Reference

### What Was Added

**Menu Options**:
- Option 28: Format drive
- Option 29: Unformat drive (recovery info)

### Implementation

#### Format Drive (Option 28)
```rust
pub fn format_drive() {
    // 1. Prompts for drive letter (e.g., D)
    // 2. Validates single letter input
    // 3. Shows clear warning
    // 4. Asks for "yes" confirmation
    // 5. Executes: format D:
    // 6. Reports success/failure
}
```

Features:
- ✓ Input validation (letter only)
- ✓ Clear warning message
- ✓ Confirmation required ("yes")
- ✓ Windows-only (protected by #[cfg])
- ✓ Error handling

#### Unformat Drive (Option 29)
```rust
pub fn unformat_drive() {
    // 1. Displays recovery information
    // 2. Lists recommended tools:
    //    - EaseUS, Recuva (Windows)
    //    - TestDisk/PhotoRec (Linux)
    //    - Professional recovery services
    // 3. Explains why automated recovery is risky
}
```

Features:
- ✓ Information-only (safe)
- ✓ Recommends proven tools
- ✓ No destructive operations
- ✓ User educates about recovery options

### Menu Display

```
...
23. Split file
24. Join file chunks
26. Encrypt file
27. Decrypt file
28. Format drive          ← NEW
29. Unformat drive        ← NEW
25. Exit
```

### Usage Example

**Format a drive**:
```
Select: 28
Enter drive letter to format (e.g., D): D
WARNING: Formatting will erase ALL data on drive D:
Are you sure? (yes/no): yes
Attempting to format drive D...
Drive D formatted successfully.
```

**Wrong confirmation**:
```
Select: 28
Enter drive letter to format (e.g., D): D
WARNING: Formatting will erase ALL data on drive D:
Are you sure? (yes/no): no
Format cancelled.
```

**Get recovery information**:
```
Select: 29
Unformat feature requires specialized recovery tools.
Options:
1. Use dedicated recovery software (e.g., EaseUS, Recuva)
2. Use Linux tools like testdisk/photorec
3. Contact data recovery services

Automated unformat is not safe to implement in a file manager.
```

### Files Modified

1. **src/main.rs**
   - Added menu display lines for options 28 & 29
   - Added match cases for options 28 & 29

2. **src/actions.rs**
   - Added `pub fn format_drive()`
   - Added `pub fn unformat_drive()`

### Ready to Build

Run: `cargo build`

Then test with: `cargo run`

Select 28 or 29 to test the new functionality.

---

**Status**: ✓ Complete and ready for compilation
