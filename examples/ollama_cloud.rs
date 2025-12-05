use rig::{
    agent::stream_to_stdout, client::CompletionClient, providers::groq::Client,
    streaming::StreamingPrompt,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().unwrap();
    let api_key = std::env::var("OLLAMA_API_KEY").unwrap();

    // openai::Client generates incompatible endpoints
    // ollama::Client cannot set api_key on header
    let client: Client = Client::builder()
        .base_url("https://ollama.com/v1")
        .api_key(api_key)
        .build()
        .unwrap();

    let agent = client.agent("gpt-oss:20b-cloud").temperature(0.0).build();

    let mut stream = agent.stream_prompt("Hi").await;
    let res = stream_to_stdout(&mut stream).await.unwrap();
    // 0 tokens in ollama cloud even if correct responses are sent back. See https://ollama.com/settings.
    println!("\nToken usage response: {usage:?}", usage = res.usage());
    println!("Final response: {}", res.response());
}
