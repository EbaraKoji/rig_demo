use rig::{
    agent::stream_to_stdout,
    client::{CompletionClient, Nothing},
    providers::ollama,
    streaming::StreamingPrompt,
};

#[tokio::main]
async fn main() {
    // run `cargo run 2>/dev/null` to disable bunch of req logs from rig crate.
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let agent = client.agent("llama3.2:3b").temperature(0.0).build();
    let mut stream = agent.stream_prompt("Who are you?").await;
    let res = stream_to_stdout(&mut stream).await.unwrap();

    println!("Token usage response: {usage:?}", usage = res.usage());
    println!("Final text response: {message:?}", message = res.response());
}
