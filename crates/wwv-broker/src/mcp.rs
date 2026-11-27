use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use serde_json::{json, Value};

pub const ROBINHOOD_MCP_URL: &str = "https://agent.robinhood.com/mcp/trading";

pub struct RobinhoodMcpClient {
    session_id: Option<String>,
    next_id: u64,
}

impl Default for RobinhoodMcpClient {
    fn default() -> Self {
        Self {
            session_id: None,
            next_id: 1,
        }
    }
}

fn parse_mcp_body(body: &str) -> Result<Value, String> {
    let trimmed = body.trim();
    if trimmed.is_empty() {
        return Err("empty MCP response".into());
    }
    if trimmed.starts_with('{') {
        return serde_json::from_str(trimmed).map_err(|error| format!("invalid MCP JSON: {error}"));
    }
    let mut data = String::new();
    for line in trimmed.lines() {
        if let Some(rest) = line.strip_prefix("data:") {
            data.push_str(rest.trim_start());
            data.push('\n');
        }
    }
    if data.trim().is_empty() {
        return Err(format!(
            "unsupported MCP response: {}",
            &trimmed[..trimmed.len().min(160)]
        ));
    }
    serde_json::from_str(data.trim()).map_err(|error| format!("invalid MCP SSE JSON: {error}"))
}

fn headers(access_token: &str, session_id: Option<&str>) -> Result<HeaderMap, String> {
    let mut headers = HeaderMap::new();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(
        ACCEPT,
        HeaderValue::from_static("application/json, text/event-stream"),
    );
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {access_token}"))
            .map_err(|_| "invalid bearer token")?,
    );
    if let Some(session_id) = session_id {
        headers.insert(
            "Mcp-Session-Id",
            HeaderValue::from_str(session_id).map_err(|_| "invalid MCP session id")?,
        );
    }
    Ok(headers)
}

fn rpc_error(value: &Value) -> Result<Value, String> {
    if let Some(error) = value.get("error") {
        return Err(error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("MCP RPC error")
            .to_owned());
    }
    value
        .get("result")
        .cloned()
        .ok_or_else(|| "MCP response missing result".to_owned())
}

impl RobinhoodMcpClient {
    async fn rpc(
        &mut self,
        http: &reqwest::Client,
        access_token: &str,
        method: &str,
        params: Value,
    ) -> Result<Value, String> {
        let id = self.next_id;
        self.next_id += 1;
        let response = http
            .post(ROBINHOOD_MCP_URL)
            .headers(headers(access_token, self.session_id.as_deref())?)
            .json(&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}))
            .send()
            .await
            .map_err(|error| format!("MCP transport failed: {error}"))?;
        if response.status().as_u16() == 401 {
            return Err("authentication_required".into());
        }
        if !response.status().is_success() {
            return Err(format!("MCP HTTP {}", response.status()));
        }
        if let Some(session) = response
            .headers()
            .get("Mcp-Session-Id")
            .and_then(|value| value.to_str().ok())
        {
            self.session_id = Some(session.to_owned());
        }
        let body = response
            .text()
            .await
            .map_err(|error| format!("MCP body failed: {error}"))?;
        let value = parse_mcp_body(&body)?;
        rpc_error(&value)
    }

    pub async fn initialize(
        &mut self,
        http: &reqwest::Client,
        access_token: &str,
    ) -> Result<(), String> {
        if self.session_id.is_some() {
            return Ok(());
        }
        self.rpc(
            http,
            access_token,
            "initialize",
            json!({
                "protocolVersion":"2025-03-26",
                "capabilities":{},
                "clientInfo":{"name":"worldwideview-rust","version":env!("CARGO_PKG_VERSION")}
            }),
        )
        .await?;
        let _ = http
            .post(ROBINHOOD_MCP_URL)
            .headers(headers(access_token, self.session_id.as_deref())?)
            .json(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
            .send()
            .await;
        Ok(())
    }

    pub async fn call_tool(
        &mut self,
        http: &reqwest::Client,
        access_token: &str,
        name: &str,
        arguments: Value,
    ) -> Result<Value, String> {
        if self.session_id.is_none() {
            self.initialize(http, access_token).await?;
        }
        let result = self
            .rpc(
                http,
                access_token,
                "tools/call",
                json!({"name":name,"arguments":arguments}),
            )
            .await;
        match result {
            Ok(result) => extract_tool_payload(result),
            Err(error) if error == "authentication_required" => Err(error),
            Err(_) => {
                self.session_id = None;
                self.initialize(http, access_token).await?;
                let result = self
                    .rpc(
                        http,
                        access_token,
                        "tools/call",
                        json!({"name":name,"arguments":arguments}),
                    )
                    .await?;
                extract_tool_payload(result)
            }
        }
    }
}

fn extract_tool_payload(result: Value) -> Result<Value, String> {
    if result
        .get("isError")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        let text = result
            .get("content")
            .and_then(Value::as_array)
            .and_then(|content| content.first())
            .and_then(|item| item.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("Robinhood tool error");
        return Err(text.to_owned());
    }
    if let Some(structured) = result.get("structuredContent") {
        return Ok(structured.clone());
    }
    if let Some(text) = result
        .get("content")
        .and_then(Value::as_array)
        .and_then(|content| content.first())
        .and_then(|item| item.get("text"))
        .and_then(Value::as_str)
    {
        return serde_json::from_str(text)
            .map_err(|_| Value::String(text.to_owned()))
            .or_else(|_| Ok(Value::String(text.to_owned())));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sse_json_response() {
        let value = parse_mcp_body(
            "event: message\ndata: {\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"ok\":true}}\n\n",
        )
        .unwrap();
        assert_eq!(value["result"]["ok"], true);
    }
}
