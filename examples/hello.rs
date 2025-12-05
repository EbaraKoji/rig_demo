use rig::{
    client::{CompletionClient, Nothing},
    completion::Prompt,
    providers::ollama,
};

#[tokio::main]
async fn main() {
    // run `cargo run 2>debug.log` to hide bunch of req logs from rig crate in terminal.
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let agent = client.agent("llama3.2:3b").temperature(0.0).build();
    let response = agent.prompt("Who are you?").await.unwrap();

    println!("Agent: {response}");
}
