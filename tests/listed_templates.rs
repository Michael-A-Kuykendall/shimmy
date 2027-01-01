#![cfg(feature = "airframe")]
use async_trait::async_trait;
use axum::{
    body::{to_bytes, Body},
    http::Request,
};
use serde_json::{json, Value};
use shimmy::{
    engine::{GenOptions, InferenceEngine, LoadedModel, ModelSpec},
    model_registry::{ModelEntry, Registry},
    AppState,
};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

type Calls = Arc<Mutex<Vec<(String, GenOptions)>>>;
#[derive(Clone, Copy)]
enum Tokens {
    Model,
}
struct Engine(Calls, Tokens);
struct Model(Calls, Tokens);
#[async_trait]
impl InferenceEngine for Engine {
    async fn load(&self, spec: &ModelSpec) -> anyhow::Result<Box<dyn LoadedModel>> {
        struct Strict(Model, Option<String>);

        #[async_trait]
        impl LoadedModel for Strict {
            fn strict_prompt_contract(&self) -> bool {
                true
            }
            async fn chat_template(&self) -> anyhow::Result<Option<String>> {
                Ok(self.1.clone())
            }
            async fn special_tokens(&self) -> anyhow::Result<Option<(String, String)>> {
                self.0.special_tokens().await
            }
            async fn generate(
                &self,
                prompt: &str,
                opts: GenOptions,
                on_token: Option<Box<dyn FnMut(String) + Send>>,
            ) -> anyhow::Result<String> {
                self.0.generate(prompt, opts, on_token).await
            }
        }

        Ok(Box::new(Strict(
            Model(self.0.clone(), self.1),
            spec.chat_template.clone(),
        )))
    }
}
#[async_trait]
impl LoadedModel for Model {
    async fn special_tokens(&self) -> anyhow::Result<Option<(String, String)>> {
        match self.1 {
            Tokens::Model => Ok(Some(("<|begin_of_text|>".into(), "<|eot_id|>".into()))),
        }
    }
    async fn generate(
        &self,
        prompt: &str,
        opts: GenOptions,
        mut on_token: Option<Box<dyn FnMut(String) + Send>>,
    ) -> anyhow::Result<String> {
        self.0.lock().unwrap().push((prompt.into(), opts));
        if let Some(callback) = on_token.as_mut() {
            callback("ok".into());
        }
        Ok("ok".into())
    }
}
fn fixture(template: &str) -> (axum::Router, Calls, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.gguf");
    let mut bytes = b"GGUF".to_vec();
    bytes.extend(3u32.to_le_bytes());
    bytes.extend(0u64.to_le_bytes());
    bytes.extend(5u64.to_le_bytes());
    for (key, value) in [
        ("llama.embedding_length", 8u32),
        ("llama.block_count", 1),
        ("llama.feed_forward_length", 16),
        ("llama.attention.head_count", 2),
    ] {
        bytes.extend((key.len() as u64).to_le_bytes());
        bytes.extend(key.as_bytes());
        bytes.extend(4u32.to_le_bytes());
        bytes.extend(value.to_le_bytes());
    }
    let key = "tokenizer.chat_template";
    bytes.extend((key.len() as u64).to_le_bytes());
    bytes.extend(key.as_bytes());
    bytes.extend(8u32.to_le_bytes());
    bytes.extend((template.len() as u64).to_le_bytes());
    bytes.extend(template.as_bytes());
    std::fs::write(&path, bytes).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let mut registry = Registry::default();
    registry.register(ModelEntry {
        name: "test-chat".into(),
        base_path: path,
        lora_path: None,
        template: Some("llama3".into()),
        ctx_len: Some(512),
        n_threads: None,
    });
    let state = Arc::new(AppState::new(
        Box::new(Engine(calls.clone(), Tokens::Model)),
        registry,
    ));
    let security =
        shimmy::security::ApiSecurity::new(Some("test-credential-123456789".into()), vec![])
            .unwrap();
    (shimmy::server::router(state, security), calls, dir)
}
async fn post(app: axum::Router, path: &str, body: Value) -> (u16, String) {
    let response = app
        .oneshot(
            Request::builder()
                .uri(path)
                .method("POST")
                .header("Content-Type", "application/json")
                .header("Authorization", "Bearer test-credential-123456789")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status().as_u16();
    let body = to_bytes(response.into_body(), 1_000_000).await.unwrap();
    (status, String::from_utf8(body.to_vec()).unwrap())
}
fn tokenize(tool: &str, model: &str, prompt: &str) -> Value {
    let file = match model {
        "q06" => "Qwen3-0.6B-Q4_K_M.gguf",
        "q17" => "Qwen3-1.7B-Q4_K_M-72c5c3cb.gguf",
        "ll32" => "llama3.2-3b-instruct-dde5aa3f.gguf",
        _ => panic!("unknown model"),
    };
    let path = std::path::PathBuf::from(std::env::var_os("SHIMMY_MODELS").unwrap()).join(file);
    let output = std::process::Command::new(tool)
        .arg("-m")
        .arg(path)
        .args([
            "--offline",
            "--no-bos",
            "--ids",
            "--no-escape",
            "-p",
            prompt,
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}
#[test]
fn listed_matrix() {
    use shimmyjinja::{ChatMessage, RenderContext};
    let golden: Value = serde_json::from_str(include_str!("fixtures/listed/b11763.json")).unwrap();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for case in golden["cases"].as_array().unwrap() {
        let model = case["model"].as_str().unwrap();
        let cell = case["cell"].as_str().unwrap();
        assert!(seen.insert((model, cell)));
        let template = match model {
            "q06" => include_str!("fixtures/listed/q06.jinja"),
            "q17" => include_str!("fixtures/listed/q17.jinja"),
            "ll32" => include_str!("fixtures/listed/ll32.jinja"),
            _ => panic!("unknown fixture"),
        };
        let messages: Vec<_> = case["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| ChatMessage {
                role: m["role"].as_str().unwrap().into(),
                content: m["content"].as_str().unwrap().into(),
            })
            .collect();
        let mut ctx = RenderContext::new();
        ctx.set_flag("add_generation_prompt", true)
            .set_var("bos_token", "<|begin_of_text|>")
            .set_var("eos_token", "<|eot_id|>");
        if let Some(enabled) = case["thinking"].as_bool() {
            ctx.set_flag("enable_thinking", enabled);
        }
        let clock = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_721_952_000);
        let result = shimmyjinja::render_strict_at(template, &messages, &ctx, clock);
        match result {
            Ok(text) => {
                let mut exact = text == case["prompt"].as_str().unwrap();
                if let Ok(tool) = std::env::var("SHIMMY_LLAMA_TOKENIZE") {
                    let ids = tokenize(&tool, model, &text);
                    if ids != case["ids"] {
                        eprintln!("{model}/{cell} got {ids}, reference {}", case["ids"]);
                        exact = false;
                    }
                }
                if !exact {
                    failures.push(format!("{model}/{cell}"));
                }
            }
            Err(err) => {
                eprintln!("{model}/{cell} {err}");
                failures.push(format!("{model}/{cell}"));
            }
        }
    }
    for model in ["q06", "q17", "ll32"] {
        for cell in ["M1", "M2", "M3", "M4", "M5on", "M5off"] {
            let defined = model != "ll32" || matches!(cell, "M1" | "M2" | "M3");
            assert_eq!(seen.contains(&(model, cell)), defined);
        }
    }
    assert_eq!(seen.len(), 15);
    assert!(failures.is_empty(), "mismatches: {failures:?}");
}
#[tokio::test]
async fn tool_requests() {
    for name in ["q06", "q17", "ll32", "synthetic"] {
        let template = match name {
            "q06" => include_str!("fixtures/listed/q06.jinja"),
            "q17" => include_str!("fixtures/listed/q17.jinja"),
            "ll32" => include_str!("fixtures/listed/ll32.jinja"),
            _ => "{{ 'x'|bogus }}",
        };
        for role in ["user", "tool"] {
            let (app, calls, _dir) = fixture(template);
            let mut body = json!({"model":"test-chat","messages":[{"role":role,"content":"hello"}],"max_tokens":1});
            if role == "user" {
                body["tools"] = json!([{"type":"function","function":{"name":"weather"}}]);
            }
            let (status, body) = post(app, "/v1/chat/completions", body).await;
            let calls = calls.lock().unwrap();
            if name == "synthetic" {
                assert_eq!(status, 422);
                assert!(body.contains("unsupported_chat_template"));
                assert!(calls.is_empty());
                continue;
            }
            let refused = name == "ll32" && role == "tool";
            if refused {
                assert_eq!(status, 422, "{body}");
                assert!(body.contains("unsupported_chat_template") && body.contains("tojson"));
                assert!(calls.is_empty());
            } else {
                assert_eq!(status, 200, "{name}/{role}: {body}");
                assert_eq!(calls.len(), 1);
                let prompt = &calls[0].0;
                assert!(prompt.contains("hello"));
                assert!(!prompt.contains("weather"));
            }
        }
    }
}
#[tokio::test]
async fn routes_render_before_engine_dispatch() {
    // Reverse slicing distinguishes the current renderer from the older engine dependency.
    let template = "BEGIN{{ 'cba'[::-1] }}:{{ messages[-1].content }}:END";
    for (path, chat, stream) in [
        ("/v1/chat/completions", true, false),
        ("/v1/chat/completions", true, true),
        ("/api/generate", true, false),
        ("/api/generate", true, true),
        ("/api/generate", false, false),
        ("/v1/completions", false, false),
        ("/v1/messages", true, false),
    ] {
        let (app, calls, _dir) = fixture(template);
        let mut body = json!({"model":"test-chat","max_tokens":1,"stream":stream});
        if chat {
            body["messages"] = json!([{"role":"user","content":"probe"}]);
        } else {
            body["prompt"] = json!("probe");
        }
        let (status, response) = post(app, path, body).await;
        assert_eq!(status, 200, "{path} stream={stream}: {response}");
        let calls = calls.lock().unwrap();
        assert_eq!(calls.len(), 1, "{path}");
        let (text, options) = &calls[0];
        assert_eq!(text, "BEGINabc:probe:END", "{path} stream={stream}");
        assert!(options.raw_prompt, "{path} would render twice");
    }
}
