//! Shared domain types and deterministic starter detection logic.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity { Info, Low, Medium, High, Critical }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityEvent {
    pub event_id: Uuid,
    pub device_id: Uuid,
    pub event_type: String,
    pub observed_at: DateTime<Utc>,
    pub severity: Severity,
    pub summary: String,
    #[serde(default)]
    pub attributes: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventIngestRequest { pub events: Vec<SecurityEvent> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Detection {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub title: &'static str,
    pub rationale: String,
}

/// Safe starter rules: flag suspicious signals for analyst review; do not execute
/// commands, kill processes, or quarantine files automatically.
pub fn evaluate_event(event: &SecurityEvent) -> Vec<Detection> {
    let mut out = Vec::new();
    let kind = event.event_type.to_ascii_lowercase();
    if kind.contains("auth") && kind.contains("failure") {
        out.push(Detection { rule_id: "K360-AUTH-001", severity: Severity::Medium,
            title: "Authentication failure observed", rationale: "Review source, account, and frequency.".into() });
    }
    if kind.contains("malware") || kind.contains("tamper") {
        out.push(Detection { rule_id: "K360-ENDPOINT-001", severity: Severity::High,
            title: "Potential endpoint threat signal", rationale: "Validate telemetry and investigate the affected device.".into() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flags_auth_failure_without_taking_action() {
        let event = SecurityEvent { event_id: Uuid::nil(), device_id: Uuid::nil(),
            event_type: "authentication_failure".into(), observed_at: Utc::now(),
            severity: Severity::Low, summary: "test".into(), attributes: Value::Null };
        assert_eq!(evaluate_event(&event).len(), 1);
    }
}
