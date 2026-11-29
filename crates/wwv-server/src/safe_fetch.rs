use futures_util::StreamExt;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;
use tokio::net::lookup_host;
use url::Url;

fn is_private_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.octets()[0] == 0
        }
        IpAddr::V6(ip) => {
            ip.is_loopback()
                || ip.is_unspecified()
                || (ip.segments()[0] & 0xfe00) == 0xfc00
                || (ip.segments()[0] & 0xffc0) == 0xfe80
        }
    }
}

fn check_host_allowlist(hostname: &str) -> Result<(), String> {
    let configured = std::env::var("PROXY_HOST_ALLOWLIST").unwrap_or_default();
    if configured.trim() == "*" {
        return Ok(());
    }
    if configured.trim().is_empty() {
        return Err(
            "SSRF Error: PROXY_HOST_ALLOWLIST is not configured. Set to \"*\" to allow all (permissive) or a comma-separated host list."
                .into(),
        );
    }
    if configured
        .split(',')
        .map(str::trim)
        .any(|allowed| allowed == hostname)
    {
        return Ok(());
    }
    Err(format!(
        "SSRF Error: Host \"{hostname}\" is not in PROXY_HOST_ALLOWLIST."
    ))
}

async fn pinned_client_inner(
    url: &Url,
    timeout: Duration,
    enforce_allowlist: bool,
    allow_private: bool,
) -> Result<reqwest::Client, String> {
    let host = url.host_str().ok_or("SSRF Error: Missing host")?.to_owned();
    if enforce_allowlist {
        check_host_allowlist(&host)?;
    }
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("SSRF Error: Invalid protocol. Only HTTP and HTTPS are allowed.".into());
    }
    if !allow_private {
        if let Ok(ip) = host.parse::<IpAddr>() {
            if is_private_ip(ip) {
                return Err("SSRF Error: Private IP provided in URL.".into());
            }
        }
    }
    let port = url
        .port_or_known_default()
        .ok_or("SSRF Error: Missing port")?;
    let mut resolved = lookup_host((host.as_str(), port))
        .await
        .map_err(|error| format!("SSRF Error: DNS resolution failed - {error}"))?;
    let address = resolved
        .find(|address: &SocketAddr| allow_private || !is_private_ip(address.ip()))
        .ok_or("SSRF Error: Host resolves to a private IP.")?;
    reqwest::Client::builder()
        .resolve(&host, address)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout)
        .build()
        .map_err(|error| format!("SSRF Error: client construction failed - {error}"))
}

async fn pinned_client(url: &Url, timeout: Duration) -> Result<reqwest::Client, String> {
    pinned_client_inner(url, timeout, true, false).await
}

/// DNS-pinned client for the camera connectivity test. Applies the same
/// scheme validation, literal-IP rejection, DNS resolution pinning, and
/// redirect refusal as `pinned_client`, but replaces the global
/// `PROXY_HOST_ALLOWLIST` gate with the caller's own private-host check;
/// `allow_private` honors `WWV_PROXY_ALLOW_LOCAL` for LAN cameras.
pub async fn pinned_test_client(
    target: &str,
    timeout: Duration,
    allow_private: bool,
) -> Result<reqwest::Client, String> {
    let url = Url::parse(target).map_err(|_| "SSRF Error: Invalid URL".to_owned())?;
    pinned_client_inner(&url, timeout, false, allow_private).await
}

pub async fn safe_response(
    target: &str,
    timeout: Duration,
    user_agent: &str,
    accept: Option<&str>,
) -> Result<reqwest::Response, String> {
    let url = Url::parse(target).map_err(|_| "SSRF Error: Invalid URL".to_owned())?;
    let client = pinned_client(&url, timeout).await?;
    let mut request = client.get(url).header("user-agent", user_agent);
    if let Some(accept) = accept {
        request = request.header("accept", accept);
    }
    request
        .send()
        .await
        .map_err(|error| format!("Failed to proxy request: {}", error.without_url()))
}

pub async fn safe_bytes(
    target: &str,
    timeout: Duration,
    max_size: usize,
    user_agent: &str,
    accept: Option<&str>,
) -> Result<(reqwest::StatusCode, Option<String>, bytes::Bytes), String> {
    let response = safe_response(target, timeout, user_agent, accept).await?;
    let status = response.status();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let mut stream = response.bytes_stream();
    let mut body = bytes::BytesMut::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk
            .map_err(|error| format!("Failed to read proxied body: {}", error.without_url()))?;
        if body.len() + chunk.len() > max_size {
            return Err("SSRF Error: Response size exceeded maximum limit.".into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok((status, content_type, body.freeze()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mirrors upstream src/lib/security/ssrf.spec.ts isPrivateIP assertions.
    #[test]
    fn private_ips_are_detected() {
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "192.168.1.1",
            "172.16.0.1",
            "::1",
            "0.0.0.0",
            "169.254.169.254", // AWS/GCP metadata
        ] {
            assert!(is_private_ip(ip.parse().unwrap()), "{ip} should be private");
        }
        for ip in ["8.8.8.8", "1.1.1.1"] {
            assert!(!is_private_ip(ip.parse().unwrap()), "{ip} should be public");
        }
    }
}
