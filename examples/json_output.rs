use rig::{
    client::{CompletionClient, Nothing},
    providers::ollama,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
struct Profile {
    name: String,
    age: u8,
    languages: Vec<String>,
}

#[tokio::main]
async fn main() {
    // run `cargo run 2>/dev/null` to disable bunch of req logs from rig crate.
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let agent = client.extractor::<Profile>("qwen3:8b").build();
    let response = agent
        .extract("My name is EbaraKoji. I'm 31 y.o. I like Rust and Python.")
        .await
        .unwrap();
    println!("{:?}", response);
}
