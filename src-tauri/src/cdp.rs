use futures_util::{SinkExt, StreamExt};
use reqwest::{redirect::Policy, Client, Url};
use serde_json::{json, Value};
use std::{net::TcpListener, path::Path, time::Duration};
use tokio::{
    process::{Child, Command},
    time::{interval, timeout, MissedTickBehavior},
};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdpLaunchMode {
    Electron,
    WindowsWebView2,
}

async fn find_page(client: &Client, port: u16, child: &mut Child) -> Result<Url, String> {
    let mut ticks = interval(Duration::from_millis(250));
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        ticks.tick().await;
        if let Some(status) = child
            .try_wait()
            .map_err(|e| format!("Cannot check game process: {e}"))?
        {
            return Err(format!(
                "Game exited before the debugger was ready ({status})"
            ));
        }
        for endpoint in ["json/list", "json"] {
            let Ok(response) = client
                .get(format!("http://127.0.0.1:{port}/{endpoint}"))
                .send()
                .await
            else {
                continue;
            };
            let Ok(bytes) = response.bytes().await else {
                continue;
            };
            let Ok(targets) = serde_json::from_slice::<Vec<Value>>(&bytes) else {
                continue;
            };
            let pages = targets
                .iter()
                .filter(|t| matches!(t["type"].as_str(), Some("page" | "webview")));
            let local = pages
                .filter_map(|t| Url::parse(t["webSocketDebuggerUrl"].as_str()?).ok())
                .find(|u| {
                    let loopback =
                        matches!(u.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"));
                    u.scheme() == "ws" && u.port_or_known_default() == Some(port) && loopback
                });
            if let Some(mut url) = local {
                url.set_host(Some("127.0.0.1")).map_err(|e| e.to_string())?;
                return Ok(url);
            }
        }
    }
}

pub fn check_reply(method: &str, reply: &Value) -> Result<(), String> {
    if let Some(error) = reply.get("error") {
        return Err(format!("CDP {method} failed: {error}"));
    }
    let result = reply
        .get("result")
        .ok_or_else(|| format!("Missing CDP result for {method}"))?;
    match result.get("exceptionDetails") {
        Some(exception) => Err(format!("CDP {method} threw an exception: {exception}")),
        None => Ok(()),
    }
}

pub async fn inject(url: &str, mut js: String) -> Result<(), String> {
    let (mut ws, _) = connect_async(url)
        .await
        .map_err(|e| format!("Cannot connect to the game debugger: {e}"))?;
    let script_msg = json!({"id": 2, "method": "Page.addScriptToEvaluateOnNewDocument", "params": {"source": &js}}).to_string();
    let eval_msg = json!({"id": 3, "method": "Runtime.evaluate", "params": {"expression": &js, "awaitPromise": true}}).to_string();
    crate::guard::wipe_string(&mut js);
    let enable_msg = json!({"id": 1, "method": "Page.enable", "params": {}}).to_string();
    let steps = [
        (1, "Page.enable", enable_msg),
        (2, "Page.addScriptToEvaluateOnNewDocument", script_msg),
        (3, "Runtime.evaluate", eval_msg),
    ];
    let mut outcome = Ok(());
    for (id, method, mut payload_text) in steps {
        let send_res = ws
            .send(Message::text(std::mem::take(&mut payload_text)))
            .await
            .map_err(|e| format!("Cannot send {method}: {e}"));
        crate::guard::wipe_string(&mut payload_text);
        if let Err(e) = send_res {
            outcome = Err(e);
            break;
        }
        let step_res = loop {
            let Some(next) = ws.next().await else {
                break Err(format!("Debugger closed during {method}"));
            };
            let text = match next {
                Ok(Message::Text(text)) => text,
                Ok(_) => continue,
                Err(e) => break Err(format!("Cannot receive {method} response: {e}")),
            };
            let reply: Value = match serde_json::from_str(&text) {
                Ok(v) => v,
                Err(e) => break Err(format!("Invalid CDP response: {e}")),
            };
            if reply["id"] == id {
                break check_reply(method, &reply);
            }
        };
        if let Err(e) = step_res {
            outcome = Err(e);
            break;
        }
    }
    outcome?;
    // Chromium removes scripts registered for future documents when the session detaches.
    tokio::spawn(async move {
        while ws
            .next()
            .await
            .is_some_and(|m| m.is_ok_and(|m| !m.is_close()))
        {}
    });
    Ok(())
}

/// Launches the game with a local debugger port and injects the script. The child is killed if
/// anything fails before handoff, so a failed attempt never leaves a stray game process.
pub async fn launch_and_inject_cdp(
    exe: &Path,
    mode: CdpLaunchMode,
    js: String,
    log: impl Fn(&str, &str) + Send + Sync,
) -> Result<(String, Option<u32>), String> {
    let builder = Client::builder().no_proxy().redirect(Policy::none());
    let client = builder
        .timeout(Duration::from_secs(1))
        .build()
        .map_err(|e| e.to_string())?;
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Cannot reserve a debugger port: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let args = format!("--remote-debugging-port={port} --remote-allow-origins=*");
    let mut command = Command::new(exe);
    if let Some(dir) = exe.parent().filter(|p| !p.as_os_str().is_empty()) {
        command.current_dir(dir);
    }
    match mode {
        CdpLaunchMode::Electron => command.args(args.split(' ')),
        CdpLaunchMode::WindowsWebView2 => {
            command.env("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", &args)
        }
    };
    drop(listener);
    let mut child = command
        .spawn()
        .map_err(|e| format!("Cannot launch {}: {e}", exe.display()))?;
    log("info", "Waiting for the game's local debugger");
    let attach = async {
        let found = timeout(
            Duration::from_secs(25),
            find_page(&client, port, &mut child),
        );
        let url = found
            .await
            .map_err(|_| "No game page appeared in the debugger within 25 seconds")??;
        let done = timeout(Duration::from_secs(15), inject(url.as_str(), js));
        done.await
            .map_err(|_| "Timed out waiting for the game debugger to evaluate Cherry")?
    };
    if let Err(error) = attach.await {
        let _ = child.kill().await;
        return Err(error);
    }
    let message = "Loaded Cherry in the game renderer";
    log("info", message);
    Ok((message.into(), child.id()))
}
