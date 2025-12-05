use rig::{
    agent::stream_to_stdout,
    client::{CompletionClient, Nothing},
    http_client::HeaderMap,
    providers::ollama,
    streaming::StreamingPrompt,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().unwrap();
    let api_key = std::env::var("OLLAMA_API_KEY").unwrap();

    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(
        "Authorization",
        format!("Bearer {}", api_key).parse().unwrap(),
    );
    let client: ollama::Client = ollama::Client::from_parts(
        "https://ollama.com".to_string(),
        headers,
        client.http_client().clone(),
        client.ext().clone(),
    );

    let agent = client.agent("gpt-oss:20b-cloud").temperature(0.0).build();

    let mut stream = agent.stream_prompt("Hi").await;
    let res = stream_to_stdout(&mut stream).await.unwrap();
    // 0 tokens in ollama cloud even if correct responses are sent back. See https://ollama.com/settings.
    println!("\nToken usage response: {usage:?}", usage = res.usage());
    println!("Final response: {}", res.response());
}
