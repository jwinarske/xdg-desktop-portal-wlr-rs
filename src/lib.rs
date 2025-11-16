use anyhow::Result;

/// Portal interface for xdg-desktop-portal-wlr
pub struct Portal {
    sessions: Vec<String>,
}

impl Portal {
    /// Create a new Portal instance
    pub fn new() -> Self {
        Self {
            sessions: Vec::new(),
        }
    }

    /// Take a screenshot (stub implementation)
    pub async fn screenshot(&self) -> Result<String> {
        Ok("screenshot_data_stub".to_string())
    }

    /// Start a screencast session (stub implementation)
    pub async fn screencast(&mut self) -> Result<String> {
        let session_id = format!("session_{}", self.sessions.len());
        self.sessions.push(session_id.clone());
        Ok(session_id)
    }

    /// List active sessions (stub implementation)
    pub async fn list_sessions(&self) -> Result<Vec<String>> {
        Ok(self.sessions.clone())
    }

    /// Select a source for capture (stub implementation)
    pub async fn select_source(&self, source_id: &str) -> Result<String> {
        Ok(format!("selected_source_{}", source_id))
    }

    /// Stop a session (stub implementation)
    pub async fn stop_session(&mut self, session_id: &str) -> Result<()> {
        self.sessions.retain(|s| s != session_id);
        Ok(())
    }
}

impl Default for Portal {
    fn default() -> Self {
        Self::new()
    }
}
