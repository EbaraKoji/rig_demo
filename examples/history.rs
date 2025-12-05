use rig::{
    agent::stream_to_stdout,
    client::{CompletionClient, Nothing},
    message::Message,
    providers::ollama,
    streaming::StreamingChat,
};

#[tokio::main]
async fn main() {
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let agent = client
        .agent("qwen3:8b")
        .preamble("You are a helpful assistant. Answer questions precisely and concisely.")
        .temperature(0.0)
        .build();
    let messages = vec![
        Message::user("Hi, I'm Ebara! I'm a big fan of Actix Web!"),
        Message::assistant("Hello Ebara! How can I help you?"),
    ];
    let mut stream = agent
        .stream_chat("What do you guess is my favorite language?", messages)
        .await;
    let res = stream_to_stdout(&mut stream).await.unwrap();

    println!("\nToken usage response: {usage:?}", usage = res.usage());
}
