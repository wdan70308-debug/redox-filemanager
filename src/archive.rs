use std::fs::File;
use std::path::Path;
use std::process::Command;
use zip::read::ZipArchive;

pub fn is_7z_available() -> bool {
    Command::new("7z").arg("--help").output().is_ok()
}

pub fn list_archive(path: &str) -> Result<String, String> {
    if !Path::new(path).exists() {
        return Err(format!("Archive not found: {}", path));
    }
    
    // Try 7z first
    if is_7z_available() {
        let output = Command::new("7z")
            .arg("l")
            .arg(path)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            return Ok(String::from_utf8_lossy(&output.stdout).to_string());
        }
    }
    
    // Fallback: Pure-Rust ZIP support only
    if path.ends_with(".zip") {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let mut archive = ZipArchive::new(file).map_err(|e| e.to_string())?;
        let mut out = String::new();
        for i in 0..archive.len() {
            let f = archive.by_index(i).map_err(|e| e.to_string())?;
            out.push_str(&format!("{}\n", f.name()));
        }
        Ok(out)
    } else {
        Err("Unsupported archive format. Use 7z CLI for .tar/.gz files".to_string())
    }
}

pub fn extract_archive(path: &str, dest: &str, _password: Option<&str>) -> Result<String, String> {
    if !Path::new(path).exists() {
        return Err(format!("Archive not found: {}", path));
    }
    
    if is_7z_available() {
        let output = Command::new("7z")
            .arg("x")
            .arg(format!("-o{}", dest))
            .arg(path)
            .output()
            .map_err(|e| e.to_string())?;
        if output.status.success() {
            return Ok("Archive extracted successfully".to_string());
        }
    }
    
    Err("Unable to extract archive. Ensure 7z is installed or use ZIP format.".to_string())
}

pub fn create_archive(files: &[&str], output: &str, _format: Option<&str>, _password: Option<&str>) -> Result<String, String> {
    if is_7z_available() {
        let mut cmd = Command::new("7z");
        cmd.arg("a").arg(output);
        for file in files {
            cmd.arg(file);
        }
        let output_res = cmd.output().map_err(|e| e.to_string())?;
        if output_res.status.success() {
            return Ok(format!("Archive created: {}", output));
        }
    }
    
    Err("Unable to create archive. Ensure 7z is installed.".to_string())
}
