//! Rust translation of upstream `packages/wwv-ci-probe/src/seeder.ts`.
//!
//! Polls Redis for `data:<name>:live` and validates that the seeder produced a
//! non-empty payload in one of the three accepted shapes (see
//! docs/upstream/data-engine-architecture.md §7).

use crate::payload_shape::{validate_payload_string, PayloadValidation};
use redis::AsyncCommands;
use std::time::{Duration, Instant};

/// true if a valid payload arrived within the timeout; false otherwise.
/// Fatal probe errors (transport failures mid-poll) surface as `Err`.
pub async fn probe_seeder(name: &str, redis_url: &str, timeout_ms: u64) -> Result<bool, String> {
    let key = format!("data:{name}:live");
    let client = redis::Client::open(redis_url).map_err(|err| err.to_string())?;
    let mut conn = match client.get_multiplexed_async_connection().await {
        Ok(conn) => conn,
        Err(err) => {
            eprintln!("[seeder] cannot connect to Redis at {redis_url}: {err}");
            return Ok(false);
        }
    };

    println!("[seeder] waiting for {key} (timeout {timeout_ms}ms)");

    let deadline = Instant::now() + Duration::from_millis(timeout_ms);
    let poll_interval = Duration::from_millis(1000);

    while Instant::now() < deadline {
        let raw: Option<String> = conn.get(&key).await.map_err(|err| err.to_string())?;
        if let Some(raw) = raw.filter(|raw| !raw.is_empty()) {
            return match validate_payload_string(&raw) {
                PayloadValidation::Err(reason) => {
                    eprintln!("[seeder] payload present but invalid: {reason}");
                    Ok(false)
                }
                PayloadValidation::Ok(shape) => {
                    println!(
                        "[seeder] OK — {key} populated (shape: {}, bytes: {})",
                        shape.as_str(),
                        raw.len()
                    );
                    Ok(true)
                }
            };
        }
        tokio::time::sleep(poll_interval).await;
    }

    eprintln!("[seeder] timed out — {key} never populated within {timeout_ms}ms");
    Ok(false)
}
