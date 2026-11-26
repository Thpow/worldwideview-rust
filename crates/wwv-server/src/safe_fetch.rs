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

async fn pinned_client(url: &Url, timeout: Duration) -> Result<reqwest::Client, String> {
    let host = url.host_str().ok_or("SSRF Error: Missing host")?.to_owned();
    check_host_allowlist(&host)?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("SSRF Error: Invalid protocol. Only HTTP and HTTPS are allowed.".into());
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        if is_private_ip(ip) {
            return Err("SSRF Error: Private IP provided in URL.".into());
        }
    }
    let port = url
        .port_or_known_default()
        .ok_or("SSRF Error: Missing port")?;
    let mut resolved = lookup_host((host.as_str(), port))
        .await
        .map_err(|error| format!("SSRF Error: DNS resolution failed - {error}"))?;
    let address = resolved
        .find(|address: &SocketAddr| !is_private_ip(address.ip()))
        .ok_or("SSRF Error: Host resolves to a private IP.")?;
    reqwest::Client::builder()
        .resolve(&host, address)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(timeout)
        .build()
        .map_err(|error| format!("SSRF Error: client construction failed - {error}"))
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
        .map_err(|error| format!("Failed to proxy request: {error}"))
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
        let chunk = chunk.map_err(|error| format!("Failed to read proxied body: {error}"))?;
        if body.len() + chunk.len() > max_size {
            return Err("SSRF Error: Response size exceeded maximum limit.".into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok((status, content_type, body.freeze()))
}
