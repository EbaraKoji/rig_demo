use rig::{
    agent::stream_to_stdout,
    client::{CompletionClient, Nothing},
    providers::ollama,
    streaming::StreamingPrompt,
};
use rig_tool_macro::tool;

#[tool(description = "Search current weather info.
Input parameters:
- location: location for searching weather info
")]
async fn weather(location: String) -> Result<String, anyhow::Error> {
    Ok(format!("It is windy, 13.4°C in {location}!"))
}

#[tokio::main]
async fn main() {
    // run `cargo run 2>/dev/null` to disable bunch of req logs from rig crate.
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let agent = client
        .agent("qwen3:8b")
        .temperature(0.0)
        .tool(Weather)
        .build();
    let query = "What is the weather in Tokyo?";

    let mut stream = agent.stream_prompt(query).await;
    let res = stream_to_stdout(&mut stream).await.unwrap();
    println!("Token usage response: {usage:?}", usage = res.usage());
}
