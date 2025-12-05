use rig::{
    agent::stream_to_stdout,
    client::{CompletionClient, Nothing},
    providers::ollama,
    streaming::StreamingPrompt,
};
use serde_json::json;

#[tokio::main]
async fn main() {
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();

    let agent = client
        .agent("qwen3:8b")
        .temperature(0.0)
        .additional_params(json!({"think": false}))
        .build();

    let mut stream = agent.stream_prompt("Hi").await;
    let res = stream_to_stdout(&mut stream).await.unwrap();

    // 0 tokens in ollama cloud even if correct responses are sent back. See https://ollama.com/settings.
    println!("\nToken usage response: {usage:?}", usage = res.usage());
    println!("Final response: {}", res.response());
}
