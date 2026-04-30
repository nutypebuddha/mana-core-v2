use crate::KernelError;
use kernel_api::SimulationEvent;
use std::collections::HashMap;

/// Ollama-based narrator for generating flavor text
pub struct Narrator {
    endpoint: String,
    model: String,
}

impl Narrator {
    pub fn new() -> Self {
        Self {
            endpoint: "http://localhost:11434".to_string(),
            model: "phi3".to_string(),
        }
    }

    pub fn with_config(endpoint: &str, model: &str) -> Self {
        Self {
            endpoint: endpoint.to_string(),
            model: model.to_string(),
        }
    }

    /// Generate flavor text for a batch of events
    pub fn generate_flavor(&self, events: &[&SimulationEvent]) -> Result<String, KernelError> {
        if events.is_empty() {
            return Ok(String::new());
        }

        // Build prompt from events
        let event_descriptions: Vec<String> = events
            .iter()
            .map(|e| {
                format!(
                    "{}: {} {}",
                    e.event_type,
                    e.source.as_deref().unwrap_or("unknown"),
                    e.target.as_deref().unwrap_or("")
                )
            })
            .collect();

        let prompt = format!(
            "Describe these combat events in 2-3 sentences with a gritty tone:\n{}",
            event_descriptions.join("\n")
        );

        // Call Ollama API
        let response = ureq::post(&format!("{}/api/generate", self.endpoint))
            .send_json(ureq::json!({
                "model": self.model,
                "prompt": prompt,
                "stream": false,
            }))
            .map_err(|e| KernelError::Narrator(format!("HTTP error: {}", e)))?;

        let json: HashMap<String, serde_json::Value> = response.into_json()
            .map_err(|e| KernelError::Narrator(format!("JSON parse error: {}", e)))?;

        let flavor = json
            .get("response")
            .and_then(|v| v.as_str())
            .unwrap_or("The battle continues...")
            .to_string();

        Ok(flavor)
    }
}

impl Default for Narrator {
    fn default() -> Self {
        Self::new()
    }
}
