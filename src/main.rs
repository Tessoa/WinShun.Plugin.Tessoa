#![cfg_attr(not(test), windows_subsystem = "windows")]

mod platform;
mod plugin;

use serde_json::{Value, json};
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let mut plugin = plugin::Plugin::default();
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let method = msg["method"].as_str().unwrap_or("");
        // 通知没有 id。只处理设置等状态更新，绝不从通知执行动作。
        if matches!(method, "initialize" | "settingsChanged" | "appearance") {
            plugin.configure(&msg["params"]);
        }
        if let Some(id) = msg.get("id").filter(|v| v.is_number() || v.is_string()) {
            let mut reply = json!({"jsonrpc":"2.0", "id":id});
            match method {
                "initialize" => reply["result"] = json!({"protocolVersion":"1", "name":"Tessoa"}),
                "query" => reply["result"] = plugin.query(&msg["params"]),
                "action" => reply["result"] = plugin.action(&msg["params"]),
                "shutdown" => reply["result"] = json!({}),
                _ => reply["error"] = json!({"code":-32601, "message":"Method not found"}),
            }
            serde_json::to_writer(&mut out, &reply)?;
            writeln!(out)?;
            out.flush()?;
        }
        if method == "shutdown" {
            break;
        }
    }
    Ok(())
}
