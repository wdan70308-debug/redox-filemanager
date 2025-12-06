// Simple Terminal UI - Pure Rust, No Dependencies
use std::io::{self, Write};

pub fn run_gui() -> Result<(), String> {
    println!("\n╔════════════════════════════════════════════╗");
    println!("║   Redox File Manager - Terminal UI        ║");
    println!("╚════════════════════════════════════════════╝\n");
    
    loop {
        println!("\n📁 Main Menu:");
        println!("   1. List files");
        println!("   2. Copy file");
        println!("   3. Delete file");
        println!("   4. Rename file");
        println!("   5. Move file");
        println!("   6. Create directory");
        println!("   7. Search files");
        println!("   8. Change directory");
        println!("   9. Create file");
        println!("  10. Back to main menu\n");
        
        print!("Enter choice (1-10): ");
        io::stdout().flush().ok();
        
        let mut choice = String::new();
        io::stdin().read_line(&mut choice).ok();
        
        match choice.trim() {
            "1" => crate::fs::list_files(),
            "2" => crate::actions::copy_file(),
            "3" => crate::actions::delete_file(),
            "4" => crate::actions::rename_file(),
            "5" => crate::actions::move_file(),
            "6" => crate::actions::create_directory(),
            "7" => crate::fs::search_files(),
            "8" => crate::navigation::change_directory(),
            "9" => crate::actions::create_file(),
            "10" => {
                println!("\nExiting GUI...");
                break;
            }
            _ => println!("❌ Invalid choice"),
        }
    }
    
    Ok(())
}
