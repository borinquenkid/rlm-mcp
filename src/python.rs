#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uv_binary_check() {
        let manager = PythonManager::new();
        let installed = manager.is_uv_installed();
        eprintln!("UV installed: {}", installed);
    }
}

use std::process::Command;

/// Where install.sh puts the Python bridge and its environment.
pub fn bridge_dir() -> Result<std::path::PathBuf, String> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(|h| std::path::PathBuf::from(h).join(".cache")))
        .ok_or_else(|| "No home directory found".to_string())?;
    Ok(base.join("rlm-mcp").join("bridge"))
}

pub struct PythonManager {}

impl PythonManager {
    pub fn new() -> Self {
        Self {}
    }

    pub fn is_uv_installed(&self) -> bool {
        Command::new("uv")
            .arg("--version")
            .output()
            .is_ok()
    }

    /// Checks only. Installing is the job of install.sh, never of the server.
    pub fn ensure_ready(&self) -> Result<(), String> {
        if !self.is_uv_installed() {
            return Err("uv is not installed. Run install.sh from the rlm-mcp repository.".to_string());
        }
        let dir = bridge_dir()?;
        if !dir.join("rlm_bridge.py").is_file() || !dir.join(".venv").is_dir() {
            return Err(format!("The Python bridge is not set up in {}. Run install.sh from the rlm-mcp repository.", dir.display()));
        }
        Ok(())
    }
}
