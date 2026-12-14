//! Minimal agent connectivity probe. OS telemetry collectors are deliberately
//! separate platform-specific milestones; this binary does not claim EDR coverage.
use std::env;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter("info").init();
    let api = env::var("KAVACH_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".into());
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(5)).build()?;
    let response = client.get(format!("{api}/health")).send().await?;
    if !response.status().is_success() { anyhow::bail!("API health check returned {}", response.status()); }
    info!("KAVACH 360 API reachable; agent telemetry collector is not enabled in this milestone");
    Ok(())
}
