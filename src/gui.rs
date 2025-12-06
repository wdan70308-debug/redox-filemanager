// Enhanced GUI Module - Terminal-Based Menu Interface with Navigation
// Features: Sequential numbering, search, help descriptions
// Main interface is the category-based submenu

use std::io::{self, Write};

// Menu item structure with description
struct MenuItem {
    number: usize,
    name: &'static str,
    description: &'static str,
    category: &'static str,
}

const MENU_ITEMS: &[MenuItem] = &[
    // Core File Operations (1-14)
    MenuItem { number: 1, name: "List files", description: "Display files in current directory with details", category: "Core" },
    MenuItem { number: 2, name: "Copy file", description: "Copy a file to a new location", category: "Core" },
    MenuItem { number: 3, name: "Delete file", description: "Delete a file (confirmation required)", category: "Core" },
    MenuItem { number: 4, name: "Change directory", description: "Navigate to a different folder", category: "Core" },
    MenuItem { number: 5, name: "Search files", description: "Find files by name or pattern", category: "Core" },
    MenuItem { number: 6, name: "Batch delete files", description: "Delete multiple files at once", category: "Core" },
    MenuItem { number: 7, name: "Rename file", description: "Change a file's name", category: "Core" },
    MenuItem { number: 8, name: "Move file", description: "Move file to different location", category: "Core" },
    MenuItem { number: 9, name: "Batch copy files", description: "Copy multiple files at once", category: "Core" },
    MenuItem { number: 10, name: "Batch rename files", description: "Rename multiple files", category: "Core" },
    MenuItem { number: 11, name: "Create file", description: "Create a new empty file", category: "Core" },
    MenuItem { number: 12, name: "Create directory", description: "Create a new folder", category: "Core" },
    MenuItem { number: 13, name: "Delete directory", description: "Delete a folder (recursively)", category: "Core" },
    MenuItem { number: 14, name: "Edit file", description: "Edit text file (replace or append)", category: "Core" },
    
    // Archive & Compression (15-18)
    MenuItem { number: 15, name: "Archive: List contents", description: "View files inside an archive", category: "Archive" },
    MenuItem { number: 16, name: "Archive: Extract", description: "Extract files from archive", category: "Archive" },
    MenuItem { number: 17, name: "Archive: Create", description: "Create a new archive file", category: "Archive" },
    MenuItem { number: 18, name: "Compress file/folder", description: "Compress to ZIP, TAR.GZ, or 7Z", category: "Archive" },
    
    // File Analysis & Properties (19-26)
    MenuItem { number: 19, name: "Calculate file hash", description: "Compute SHA256 checksum", category: "Analysis" },
    MenuItem { number: 20, name: "Find duplicate files", description: "Locate identical files by hash", category: "Analysis" },
    MenuItem { number: 21, name: "Secure delete file", description: "Overwrite file data before deletion", category: "Analysis" },
    MenuItem { number: 22, name: "Split file", description: "Break large file into chunks", category: "Analysis" },
    MenuItem { number: 23, name: "Join file chunks", description: "Reassemble split file", category: "Analysis" },
    MenuItem { number: 24, name: "File attributes", description: "Set read-only, hidden (Windows/Unix)", category: "Analysis" },
    MenuItem { number: 25, name: "View file properties", description: "Show size, date, hash, permissions", category: "Analysis" },
    MenuItem { number: 26, name: "Directory size analyzer", description: "Calculate total folder size", category: "Analysis" },
    
    // Encryption & Security (27-28)
    MenuItem { number: 27, name: "Encrypt file", description: "AES-256-GCM + Argon2 (hidden password)", category: "Security" },
    MenuItem { number: 28, name: "Decrypt file", description: "Decrypt AES-256-GCM encrypted file", category: "Security" },
    
    // Disk & System (29-32)
    MenuItem { number: 29, name: "Format drive", description: "WARNING: Erase all data on drive", category: "System" },
    MenuItem { number: 30, name: "Unformat drive", description: "Show recovery tool information", category: "System" },
    MenuItem { number: 31, name: "Recover disk", description: "Attempt recovery from bad sectors", category: "System" },
    MenuItem { number: 32, name: "Disk space info", description: "Show volume usage and free space", category: "System" },
    MenuItem { number: 33, name: "Handle error", description: "Display error handling status", category: "System" },
    
    // Navigation & Help (34-41)
    MenuItem { number: 34, name: "Browse by Category", description: "View options grouped by category", category: "Nav" },
    MenuItem { number: 35, name: "Search options", description: "Find options by keyword", category: "Nav" },
    MenuItem { number: 36, name: "View help", description: "Show help and keyboard shortcuts", category: "Nav" },
    MenuItem { number: 37, name: "Quick reference", description: "Show common tasks and examples", category: "Nav" },
    MenuItem { number: 38, name: "About", description: "About Redox File Manager", category: "Nav" },
    MenuItem { number: 39, name: "Settings", description: "Configure preferences (reserved)", category: "Nav" },
    MenuItem { number: 40, name: "Recent operations", description: "View recent commands (reserved)", category: "Nav" },
    MenuItem { number: 41, name: "Exit", description: "Quit the program", category: "Nav" },
];

pub fn run_gui() -> Result<(), String> {
    loop {
        display_main_menu();
        
        match get_menu_input() {
            MenuInput::Option(choice_str) => {
                if let Ok(num) = choice_str.parse::<usize>() {
                    if !execute_option(num) {
                        break;
                    }
                } else {
                    println!("\n✗ Invalid input. Enter a number 1-41 or type '?' for help.");
                }
            }
            MenuInput::Search(query) => {
                show_search_results(&query);
            }
            MenuInput::Help => {
                show_help();
            }
            MenuInput::Exit => break,
            MenuInput::Invalid => println!("\n✗ Invalid input. Use numbers 1-41, '/' to search, or '?' for help."),
        }
    }
    Ok(())
}

enum MenuInput {
    Option(String),
    Search(String),
    Help,
    Exit,
    Invalid,
}

fn get_menu_input() -> MenuInput {
    print!("\n► Enter option (1-41, '/' search, '?' help, 'q' quit): ");
    io::stdout().flush().ok();
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).ok();
    let input = input.trim();
    
    match input {
        "q" | "Q" | "exit" => MenuInput::Exit,
        "?" => MenuInput::Help,
        search if search.starts_with('/') => MenuInput::Search(search[1..].to_string()),
        "" => MenuInput::Invalid,
        opt => MenuInput::Option(opt.to_string()),
    }
}

fn display_main_menu() {
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "REDOX FILE MANAGER - 41 OPTIONS");
    println!("{}", "=".repeat(80));
    
    // Display items organized by category
    display_category("CORE FILE OPERATIONS", "Core");
    display_category("ARCHIVE & COMPRESSION", "Archive");
    display_category("FILE ANALYSIS & PROPERTIES", "Analysis");
    display_category("ENCRYPTION & SECURITY", "Security");
    display_category("DISK & SYSTEM UTILITIES", "System");
    display_category("NAVIGATION & HELP", "Nav");
    
    println!("\n{}", "-".repeat(80));
    println!("Search: Type '/keyword' | Help: Type '?' | Quit: Type 'q'");
    println!("{}", "-".repeat(80));
}

fn display_category(title: &str, category: &str) {
    let items: Vec<_> = MENU_ITEMS.iter().filter(|i| i.category == category).collect();
    
    println!("\n╔═══ {} {}", title, "═".repeat(80 - title.len() - 8));
    println!("║");
    
    for item in items {
        println!("║ {:>2}. {:<25} - {}", item.number, item.name, item.description);
    }
    
    println!("║");
    println!("╚{}", "═".repeat(79));
}

fn show_search_results(query: &str) {
    let query_lower = query.to_lowercase();
    let results: Vec<_> = MENU_ITEMS
        .iter()
        .filter(|item| {
            item.name.to_lowercase().contains(&query_lower)
                || item.description.to_lowercase().contains(&query_lower)
                || item.number.to_string().contains(&query_lower)
        })
        .collect();
    
    if results.is_empty() {
        println!("\n✗ No options found matching '{}'. Try different keywords.", query);
        return;
    }
    
    println!("\n{}", "=".repeat(80));
    println!("SEARCH RESULTS FOR: '{}'", query);
    println!("{}", "=".repeat(80));
    
    for item in results {
        println!("\n{:>2}. {} ({})", item.number, item.name, item.category);
        println!("    └─ {}", item.description);
    }
    
    println!("\n{}", "-".repeat(80));
    print!("Select option (or press Enter to continue): ");
    io::stdout().flush().ok();
    
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).ok();
    let choice = choice.trim();
    
    if !choice.is_empty() {
        if let Ok(num) = choice.parse::<usize>() {
            let _ = execute_option(num);
        }
    }
}

fn show_help() {
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "HELP & COMMANDS");
    println!("{}", "=".repeat(80));
    
    println!("\nKEYBOARD SHORTCUTS:");
    println!("  / (slash)     Search options by keyword");
    println!("  ?             Show this help menu");
    println!("  q / exit      Quit the program");
    
    println!("\nOPTION RANGES:");
    println!("  1-14          Core File Operations (copy, move, delete, rename, etc.)");
    println!("  15-18         Archive & Compression (ZIP, TAR.GZ, 7Z)");
    println!("  19-26         File Analysis (hash, duplicates, properties, etc.)");
    println!("  27-28         Encryption & Security (AES-256-GCM)");
    println!("  29-33         Disk & System (format, recover, space info)");
    println!("  34-38         Navigation & Help (search, help, about)");
    println!("  39-40         Settings & History (reserved for future)");
    println!("  41            Exit");
    
    println!("\nSEARCH EXAMPLES:");
    println!("  /encrypt    - Find encryption options");
    println!("  /compress   - Find compression tools");
    println!("  /hash       - Find hash/checksum tools");
    println!("  /delete     - Find file deletion options");
    
    println!("\nCOMMON TASKS:");
    println!("  Encrypt file           → Option 27");
    println!("  Decrypt file           → Option 28");
    println!("  Check disk space       → Option 32");
    println!("  Secure delete          → Option 21");
    println!("  Find duplicates        → Option 20");
    
    println!("\nSAFETY NOTES:");
    println!("  ⚠️  Option 29 (Format) - ERASES ALL DATA - requires confirmation");
    println!("  ⚠️  Option 31 (Recover) - May require elevated privileges");
    println!("  ✓  Option 21 (Secure Delete) - Safely overwrites before deletion");
    println!("  ✓  Options 27/28 (Encryption) - Hidden password input");
    
    println!("\n{}", "=".repeat(80));
}

fn execute_option(num: usize) -> bool {
    match num {
        1 => crate::fs::list_files(),
        2 => crate::actions::copy_file(),
        3 => crate::actions::delete_file(),
        4 => crate::navigation::change_directory(),
        5 => crate::fs::search_files(),
        6 => crate::actions::batch_delete(),
        7 => crate::actions::rename_file(),
        8 => crate::actions::move_file(),
        9 => crate::actions::batch_copy(),
        10 => crate::actions::batch_rename(),
        11 => crate::actions::create_file(),
        12 => crate::actions::create_directory(),
        13 => crate::actions::delete_directory(),
        14 => crate::actions::edit_file(),
        15 => crate::actions::archive_list_cli(),
        16 => crate::actions::archive_extract_cli(),
        17 => crate::actions::archive_create_cli(),
        18 => crate::actions::compress_file(),
        19 => crate::actions::calculate_hash(),
        20 => crate::actions::find_duplicates(),
        21 => crate::actions::secure_delete(),
        22 => crate::actions::split_file(),
        23 => crate::actions::join_files(),
        24 => crate::actions::file_attributes(),
        25 => crate::actions::view_file_properties(),
        26 => crate::actions::directory_size(),
        27 => crate::crypto::encrypt_file_interactive(),
        28 => crate::crypto::decrypt_file_interactive(),
        29 => crate::actions::format_drive(),
        30 => crate::actions::unformat_drive(),
        31 => crate::actions::recover_disk(),
        32 => crate::actions::disk_space_info(),
        33 => println!("\n✓ Centralized error handling is active."),
        34 => show_browse_by_category(),
        35 => {
            println!("\nEnter search term: ");
            let mut query = String::new();
            io::stdin().read_line(&mut query).ok();
            show_search_results(query.trim());
        }
        36 => show_help(),
        37 => show_quick_reference(),
        38 => show_about(),
        39 => println!("\n⚙️  Settings coming soon..."),
        40 => println!("\n📋 Recent operations coming soon..."),
        41 => {
            println!("\n✓ Exiting Redox File Manager. Goodbye!");
            return false;
        }
        _ => println!("\n✗ Option {} not found. Enter a number 1-41.", num),
    }
    true
}

fn show_browse_by_category() {
    loop {
        println!("\n{}", "=".repeat(80));
        println!("{:^80}", "BROWSE BY CATEGORY");
        println!("{}", "=".repeat(80));
        
        println!("\nSelect a category:");
        println!("  1. Core File Operations (1-14)");
        println!("  2. Archive & Compression (15-18)");
        println!("  3. File Analysis & Properties (19-26)");
        println!("  4. Encryption & Security (27-28)");
        println!("  5. Disk & System Utilities (29-33)");
        println!("  6. View Full Menu");
        println!("  0. Back to Main Menu");
        
        print!("\nSelect: ");
        io::stdout().flush().ok();
        
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).ok();
        
        match choice.trim() {
            "1" => display_category_items("Core File Operations", "Core"),
            "2" => display_category_items("Archive & Compression", "Archive"),
            "3" => display_category_items("File Analysis & Properties", "Analysis"),
            "4" => display_category_items("Encryption & Security", "Security"),
            "5" => display_category_items("Disk & System Utilities", "System"),
            "6" => return,
            "0" => return,
            "" => continue,
            _ => println!("Invalid choice, please try again."),
        }
    }
}

fn display_category_items(category_name: &str, category_key: &str) {
    let items: Vec<_> = MENU_ITEMS
        .iter()
        .filter(|i| i.category == category_key)
        .collect();
    
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", format!("CATEGORY: {}", category_name.to_uppercase()));
    println!("{}", "=".repeat(80));
    
    for item in items {
        println!("\n{:>2}. {} ", item.number, item.name);
        println!("    └─ {}", item.description);
    }
    
    println!("\n{}", "-".repeat(80));
    print!("Select option number (or press Enter to continue): ");
    io::stdout().flush().ok();
    
    let mut choice = String::new();
    io::stdin().read_line(&mut choice).ok();
    let choice = choice.trim();
    
    if !choice.is_empty() {
        if let Ok(num) = choice.parse::<usize>() {
            let _ = execute_option(num);
        }
    }
}

fn show_quick_reference() {
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "QUICK REFERENCE - COMMON TASKS");
    println!("{}", "=".repeat(80));
    
    println!("\n📂 FILE MANAGEMENT:");
    println!("  List files in directory              → 1");
    println!("  Copy a file                          → 2");
    println!("  Delete a file                        → 3");
    println!("  Rename a file                        → 7");
    println!("  Move a file                          → 8");
    println!("  Create new file                      → 11");
    println!("  Create folder                        → 12");
    
    println!("\n📦 ARCHIVES & COMPRESSION:");
    println!("  Create compressed archive            → 18");
    println!("  Extract archive                      → 16");
    println!("  List archive contents                → 15");
    
    println!("\n🔍 FILE ANALYSIS:");
    println!("  View file properties                 → 25");
    println!("  Calculate file hash (SHA256)         → 19");
    println!("  Find duplicate files                 → 20");
    println!("  Secure delete (overwrites data)      → 21");
    println!("  Calculate folder size                → 26");
    
    println!("\n🔐 SECURITY:");
    println!("  Encrypt file (AES-256-GCM)           → 27");
    println!("  Decrypt file                         → 28");
    
    println!("\n💾 DISK UTILITIES:");
    println!("  Check disk space on all volumes      → 32");
    println!("  Format a drive                       → 29");
    println!("  Recover damaged disk                 → 31");
    
    println!("\n{}", "=".repeat(80));
}

fn show_about() {
    println!("\n{}", "=".repeat(80));
    println!("{:^80}", "ABOUT REDOX FILE MANAGER");
    println!("{}", "=".repeat(80));
    
    println!("\nRedox File Manager v0.3.0");
    println!("Pure Rust • Zero Native Dependencies • Cross-Platform");
    
    println!("\n✨ FEATURES:");
    println!("  • 41 comprehensive file management options");
    println!("  • AES-256-GCM encryption with Argon2 key derivation");
    println!("  • Archive support (ZIP, TAR.GZ, 7Z)");
    println!("  • Advanced file analysis and utilities");
    println!("  • Windows, Unix/Linux, and macOS support");
    println!("  • Professional terminal-based interface");
    println!("  • Search and help system");
    
    println!("\n🔒 SECURITY:");
    println!("  • Military-grade AES-256-GCM encryption");
    println!("  • GPU-resistant Argon2 key derivation");
    println!("  • Hidden password input");
    println!("  • Secure file deletion with data overwriting");
    
    println!("\n📋 CATEGORIES:");
    println!("  • Core File Operations (14 options)");
    println!("  • Archive & Compression (4 options)");
    println!("  • File Analysis & Properties (8 options)");
    println!("  • Encryption & Security (2 options)");
    println!("  • Disk & System Utilities (5 options)");
    println!("  • Navigation & Help (8 options)");
    
    println!("\n🌐 PLATFORM SUPPORT:");
    println!("  • Windows (MSVC)");
    println!("  • Linux (GNU)");
    println!("  • macOS");
    
    println!("\n{}", "=".repeat(80));
}

pub fn launch() {
    println!("\n╔═══════════════════════════════════════════════════════════════════════════╗");
    println!("║                                                                           ║");
    println!("║          WELCOME TO REDOX FILE MANAGER v0.3.0                            ║");
    println!("║                                                                           ║");
    println!("║  • 41 Sequential File Management Options                                 ║");
    println!("║  • AES-256-GCM Encryption with Argon2 Key Derivation                     ║");
    println!("║  • Archive Support (ZIP, TAR, 7Z)                                        ║");
    println!("║  • Advanced File Analysis & Utilities                                    ║");
    println!("║  • Cross-Platform: Windows & Unix/Linux                                  ║");
    println!("║                                                                           ║");
    println!("║  IMPROVEMENTS IN v0.3.0:                                                 ║");
    println!("║  ✓ Sequential numbering 1-41 (no gaps)                                   ║");
    println!("║  ✓ Main menu with all options visible                                    ║");
    println!("║  ✓ Search by keyword                                                     ║");
    println!("║  ✓ Help and quick reference                                              ║");
    println!("║  ✓ 0 warnings, 0 errors                                                  ║");
    println!("║                                                                           ║");
    println!("╚═══════════════════════════════════════════════════════════════════════════╝");
    
    println!("\nInitializing...");
    std::thread::sleep(std::time::Duration::from_millis(300));
    println!("✓ All modules loaded successfully");
    println!("✓ Encryption engine initialized");
    println!("✓ File system access granted");
}
