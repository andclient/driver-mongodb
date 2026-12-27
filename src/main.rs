        //! MongoDB Driver JSON-RPC 2.0 stdio plugin binary.

        use serde_json::{Value, json};
        use std::io::{BufRead, Write};

        const PACKAGE_ID: &str = "driver-mongodb";
        const PACKAGE_VERSION: &str = "0.1.0";
        const MANIFEST_JSON: &str = include_str!("../manifest.json");

        pub fn handle_request(req: &Value) -> Value {
            let id = req.get("id").cloned().unwrap_or(Value::Null);
            let method = req.get("method").and_then(Value::as_str).unwrap_or("");
            match method {
                "initialize" => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "protocol_version": "1.0",
                        "id": PACKAGE_ID,
                        "version": PACKAGE_VERSION,
                        "manifest": serde_json::from_str::<Value>(MANIFEST_JSON).unwrap_or(Value::Null)
                    }
                }),
                "ping" => json!({"jsonrpc": "2.0", "id": id, "result": {"ok": true, "latency_ms": 0}}),
                "manifest" => json!({"jsonrpc": "2.0", "id": id, "result": serde_json::from_str::<Value>(MANIFEST_JSON).unwrap_or(Value::Null)}),
                "mcp_tools" => {
                    let m: Value = serde_json::from_str(MANIFEST_JSON).unwrap_or(json!({}));
                    json!({"jsonrpc": "2.0", "id": id, "result": m.get("mcp_tools").cloned().unwrap_or(json!([]))})
                },
                "shutdown" => json!({"jsonrpc": "2.0", "id": id, "result": {"ok": true}}),
                other => json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": format!("unsupported method: {other}")}}),
            }
        }

pub fn pipeline_is_write(stage_json: &str) -> bool {
    stage_json.contains("$out") || stage_json.contains("$merge")
}

#[test]
fn detects_write_stages() {
    assert!(pipeline_is_write(r#"[{"$out":"archive"}]"#));
    assert!(!pipeline_is_write(r#"[{"$match":{"active":true}}]"#));
}

        fn main() {
            let stdin = std::io::stdin();
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            for line in stdin.lock().lines() {
                let Ok(line) = line else { break };
                if line.trim().is_empty() { continue; }
                if let Ok(req) = serde_json::from_str::<Value>(&line) {
                    let stop = req.get("method").and_then(Value::as_str) == Some("shutdown");
                    let resp = handle_request(&req);
                    let _ = writeln!(out, "{resp}");
                    let _ = out.flush();
                    if stop { break; }
                }
            }
        }

        #[cfg(test)]
        mod tests {
            use super::*;
            #[test]
            fn initializes_and_lists_mcp_tools() {
                let init = handle_request(&json!({"jsonrpc":"2.0","id":1,"method":"initialize"}));
                assert_eq!(init["result"]["id"], PACKAGE_ID);
                let tools = handle_request(&json!({"jsonrpc":"2.0","id":2,"method":"mcp_tools"}));
                assert!(!tools["result"].as_array().unwrap().is_empty());
            }
        }
