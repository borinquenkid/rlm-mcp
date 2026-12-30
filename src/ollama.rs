#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ollama_binary_check() {
        let manager = OllamaManager::new();
        // This test might fail if ollama is not installed, which is fine for TDD
        let installed = manager.is_installed();
        eprintln!("Ollama installed: {}", installed);
    }

    #[test]
    fn test_ollama_service_check() {
        let manager = OllamaManager::new();
        // Checks if port 11434 is responding
        let running = tokio::runtime::Runtime::new().unwrap().block_on(manager.is_running());
        eprintln!("Ollama running: {}", running);
    }
}

use std::process::Command;
use tokio::net::TcpStream;

pub struct OllamaManager {
    port: u16,
}

impl OllamaManager {
    pub fn new() -> Self {
        Self { port: 11434 }
    }

    pub fn is_installed(&self) -> bool {
        Command::new("ollama")
            .arg("--version")
            .output()
            .is_ok()
    }

    pub async fn is_running(&self) -> bool {
        TcpStream::connect(format!("127.0.0.1:{}", self.port)).await.is_ok()
    }

    pub async fn ensure_ready(&self) -> Result<(), String> {
        if !self.is_installed() {
            return Err("Ollama is not installed. Run install.sh from the rlm-mcp repository.".to_string());
        }

        if !self.is_running().await {
            eprintln!("Ollama server is not running. Starting it...");
            self.start().map_err(|e| format!("Failed to start Ollama: {}", e))?;
            
            // Wait for it to become ready
            let mut attempts = 0;
            while !self.is_running().await && attempts < 10 {
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                attempts += 1;
            }
            
            if !self.is_running().await {
                return Err("Ollama server failed to start after 10 seconds.".to_string());
            }
        }

        Ok(())
    }

    pub fn start(&self) -> Result<(), String> {
        // Start 'ollama serve' in the background
        Command::new("ollama")
            .arg("serve")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to spawn ollama serve: {}", e))
    }
}
