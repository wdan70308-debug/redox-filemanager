// New admin functions for options 32, 37, 38, 39, 41

// Option 32: File attributes (read-only, hidden)
pub fn file_attributes() {
    use std::io::{self, Write};
    use std::path::Path;

    print!("Enter file path: ");
    io::stdout().flush().unwrap();
    let mut file_path = String::new();
    io::stdin().read_line(&mut file_path).unwrap();
    let file_path = file_path.trim();

    if file_path.is_empty() {
        eprintln!("No file path specified.");
        return;
    }

    if !Path::new(file_path).exists() {
        eprintln!("File does not exist: {}", file_path);
        return;
    }

    println!("\nFile Attributes Options:");
    println!("1. Set read-only");
    println!("2. Remove read-only");
    println!("3. Set hidden");
    println!("4. Remove hidden");
    println!("5. View attributes");
    print!("Choose: ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();
    let choice = choice.trim();

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        match choice {
            "1" => {
                let output = Command::new("cmd")
                    .args(&["/C", &format!("attrib +r \"{}\"", file_path)])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ File set to read-only."),
                    _ => eprintln!("✗ Failed to set read-only."),
                }
            }
            "2" => {
                let output = Command::new("cmd")
                    .args(&["/C", &format!("attrib -r \"{}\"", file_path)])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ Read-only removed."),
                    _ => eprintln!("✗ Failed to remove read-only."),
                }
            }
            "3" => {
                let output = Command::new("cmd")
                    .args(&["/C", &format!("attrib +h \"{}\"", file_path)])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ File set to hidden."),
                    _ => eprintln!("✗ Failed to set hidden."),
                }
            }
            "4" => {
                let output = Command::new("cmd")
                    .args(&["/C", &format!("attrib -h \"{}\"", file_path)])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ Hidden attribute removed."),
                    _ => eprintln!("✗ Failed to remove hidden."),
                }
            }
            "5" => {
                let output = Command::new("cmd")
                    .args(&["/C", &format!("attrib \"{}\"", file_path)])
                    .output();
                match output {
                    Ok(out) => {
                        let result = String::from_utf8_lossy(&out.stdout);
                        println!("{}", result);
                    }
                    Err(e) => eprintln!("Failed to read attributes: {}", e),
                }
            }
            _ => println!("Invalid choice."),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        use std::process::Command;
        match choice {
            "1" => {
                let output = Command::new("chmod")
                    .args(&["444", file_path])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ File set to read-only (444)."),
                    _ => eprintln!("✗ Failed to set read-only."),
                }
            }
            "2" => {
                let output = Command::new("chmod")
                    .args(&["644", file_path])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ Read-only removed (644)."),
                    _ => eprintln!("✗ Failed to remove read-only."),
                }
            }
            "3" | "4" => println!("Hidden attribute not applicable on Unix/Linux."),
            "5" => {
                let output = Command::new("ls")
                    .args(&["-lh", file_path])
                    .output();
                match output {
                    Ok(out) => {
                        let result = String::from_utf8_lossy(&out.stdout);
                        println!("{}", result);
                    }
                    Err(e) => eprintln!("Failed to read attributes: {}", e),
                }
            }
            _ => println!("Invalid choice."),
        }
    }
}

// Option 37: Compress file/folder
pub fn compress_file() {
    use std::io::{self, Write};
    use std::path::Path;

    print!("Enter file or folder path to compress: ");
    io::stdout().flush().unwrap();
    let mut source = String::new();
    io::stdin().read_line(&mut source).unwrap();
    let source = source.trim();

    if source.is_empty() {
        eprintln!("No path specified.");
        return;
    }

    if !Path::new(source).exists() {
        eprintln!("Path does not exist: {}", source);
        return;
    }

    println!("\nCompression format:");
    println!("1. ZIP");
    println!("2. TAR.GZ");
    println!("3. 7Z");
    print!("Choose: ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();
    io::stdin().read_line(&mut choice).unwrap();
    let choice = choice.trim();

    let filename = Path::new(source)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();

    match choice {
        "1" => {
            let output_file = format!("{}.zip", filename);
            #[cfg(target_os = "windows")]
            {
                use std::process::Command;
                let ps_script = format!(
                    "Compress-Archive -Path '{}' -DestinationPath '{}' -Force",
                    source, output_file
                );
                let output = Command::new("powershell")
                    .args(&["-Command", &ps_script])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ Created: {}", output_file),
                    _ => eprintln!("✗ Failed to create ZIP."),
                }
            }
            #[cfg(not(target_os = "windows"))]
            {
                use std::process::Command;
                let output = Command::new("zip")
                    .args(&["-r", &output_file, source])
                    .output();
                match output {
                    Ok(out) if out.status.success() => println!("✓ Created: {}", output_file),
                    _ => eprintln!("✗ Failed to create ZIP."),
                }
            }
        }
        "2" => {
            let output_file = format!("{}.tar.gz", filename);
            use std::process::Command;
            let output = Command::new("tar")
                .args(&["-czf", &output_file, source])
                .output();
            match output {
                Ok(out) if out.status.success() => println!("✓ Created: {}", output_file),
                _ => eprintln!("✗ Failed to create TAR.GZ."),
            }
        }
        "3" => {
            let output_file = format!("{}.7z", filename);
            use std::process::Command;
            let output = Command::new("7z")
                .args(&["a", &output_file, source])
                .output();
            match output {
                Ok(out) if out.status.success() => println!("✓ Created: {}", output_file),
                _ => eprintln!("✗ Failed to create 7Z. Ensure 7z is installed."),
            }
        }
        _ => println!("Invalid choice."),
    }
}

// Option 38: View file properties
pub fn view_file_properties() {
    use std::io::{self, Write};
    use std::fs;
    use std::path::Path;

    print!("Enter file path: ");
    io::stdout().flush().unwrap();
    let mut file_path = String::new();
    io::stdin().read_line(&mut file_path).unwrap();
    let file_path = file_path.trim();

    if file_path.is_empty() {
        eprintln!("No file path specified.");
        return;
    }

    if !Path::new(file_path).exists() {
        eprintln!("File does not exist: {}", file_path);
        return;
    }

    match fs::metadata(file_path) {
        Ok(metadata) => {
            println!("\n=== File Properties ===");
            println!("Path: {}", file_path);

            if let Some(file_name) = Path::new(file_path).file_name() {
                println!("Name: {}", file_name.to_string_lossy());
            }

            let file_size = metadata.len();
            let size_kb = file_size as f64 / 1024.0;
            let size_mb = size_kb / 1024.0;

            if size_mb > 1.0 {
                println!("Size: {} MB ({} bytes)", size_mb, file_size);
            } else if size_kb > 1.0 {
                println!("Size: {} KB ({} bytes)", size_kb, file_size);
            } else {
                println!("Size: {} bytes", file_size);
            }

            if let Ok(modified) = metadata.modified() {
                if let Ok(duration) = modified.elapsed() {
                    println!("Modified: {:?} ago", duration);
                }
            }

            println!("Is file: {}", metadata.is_file());
            println!("Is directory: {}", metadata.is_dir());
            println!("Permissions (read-only): {}", metadata.permissions().readonly());

            // Try to get file hash
            match crate::actions::calculate_hash_for_file(file_path) {
                Ok(hash) => println!("SHA256: {}", hash),
                Err(_) => println!("SHA256: (unable to calculate)"),
            }

            println!("======================");
        }
        Err(e) => eprintln!("Failed to read metadata: {}", e),
    }
}

// Option 39: Directory size analyzer
pub fn directory_size() {
    use std::io::{self, Write};
    use std::path::Path;
    use std::fs;

    print!("Enter directory path: ");
    io::stdout().flush().unwrap();
    let mut dir_path = String::new();
    io::stdin().read_line(&mut dir_path).unwrap();
    let dir_path = dir_path.trim();

    if dir_path.is_empty() {
        eprintln!("No directory path specified.");
        return;
    }

    if !Path::new(dir_path).exists() {
        eprintln!("Directory does not exist: {}", dir_path);
        return;
    }

    println!("\nCalculating directory size...");

    let total_size = calculate_dir_size(dir_path);
    let size_kb = total_size as f64 / 1024.0;
    let size_mb = size_kb / 1024.0;
    let size_gb = size_mb / 1024.0;

    println!("\n=== Directory Size ===");
    println!("Path: {}", dir_path);

    if size_gb > 1.0 {
        println!("Total Size: {:.2} GB ({} bytes)", size_gb, total_size);
    } else if size_mb > 1.0 {
        println!("Total Size: {:.2} MB ({} bytes)", size_mb, total_size);
    } else if size_kb > 1.0 {
        println!("Total Size: {:.2} KB ({} bytes)", size_kb, total_size);
    } else {
        println!("Total Size: {} bytes", total_size);
    }

    // Count items
    let item_count = count_items(dir_path);
    println!("Items: {}", item_count);
    println!("======================");
}

fn calculate_dir_size(path: &str) -> u64 {
    use std::fs;

    if let Ok(entries) = fs::read_dir(path) {
        entries
            .filter_map(|entry| entry.ok())
            .map(|entry| {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        calculate_dir_size(&entry.path().to_string_lossy())
                    } else {
                        metadata.len()
                    }
                } else {
                    0
                }
            })
            .sum()
    } else {
        0
    }
}

fn count_items(path: &str) -> usize {
    use std::fs;

    if let Ok(entries) = fs::read_dir(path) {
        entries
            .filter_map(|entry| entry.ok())
            .map(|entry| {
                if let Ok(metadata) = entry.metadata() {
                    if metadata.is_dir() {
                        1 + count_items(&entry.path().to_string_lossy())
                    } else {
                        1
                    }
                } else {
                    0
                }
            })
            .sum()
    } else {
        0
    }
}

// Option 41: Disk space info
pub fn disk_space_info() {
    use std::process::Command;

    #[cfg(target_os = "windows")]
    {
        println!("\n=== Disk Space Information ===");
        let output = Command::new("powershell")
            .args(&["-Command", "Get-Volume | Select-Object DriveLetter,Size,SizeRemaining,FileSystem | Format-Table -AutoSize"])
            .output();

        match output {
            Ok(out) => {
                let result = String::from_utf8_lossy(&out.stdout);
                println!("{}", result);
            }
            Err(e) => eprintln!("Failed to retrieve disk info: {}", e),
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        println!("\n=== Disk Space Information ===");
        let output = Command::new("df")
            .args(&["-h"])
            .output();

        match output {
            Ok(out) => {
                let result = String::from_utf8_lossy(&out.stdout);
                println!("{}", result);
            }
            Err(e) => eprintln!("Failed to retrieve disk info: {}", e),
        }
    }
}
