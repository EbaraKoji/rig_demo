use rig::{
    Embed,
    agent::stream_to_stdout,
    client::{CompletionClient, EmbeddingsClient, Nothing},
    embeddings::{EmbedError, EmbeddingsBuilder, TextEmbedder},
    providers::ollama,
    streaming::StreamingPrompt,
    vector_store::in_memory_store::InMemoryVectorStore,
};
use serde::Serialize;
use serde_json::json;

#[derive(Serialize, Clone, Debug, Eq, PartialEq, Default)]
struct Profile {
    name: String,
    age: u8,
    bio: String,
    languages: Vec<String>,
}

impl Embed for Profile {
    fn embed(&self, embedder: &mut TextEmbedder) -> Result<(), EmbedError> {
        embedder.embed(self.bio.clone());

        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let client: ollama::Client = ollama::Client::new(Nothing).unwrap();
    // XXX: client.embedding_model panics because of setting ndims None!
    let embedding_model = client.embedding_model_with_ndims("nomic-embed-text:v1.5", 512);
    let embeddings = EmbeddingsBuilder::new(embedding_model.clone())
        .documents(vec![
            Profile {
                name: "Ebara".to_string(),
                age: 31,
                bio: "Shogi player | Cooking | Reading| Football | Love summer, hate cold envs\nSoftware Engineer, an expert of Rust.".to_string(),
                languages: vec!["Rust".to_string(), "Python".to_string()],
            },
            Profile {
                name: "George".to_string(),
                age: 24,
                bio: "Chess | Skiing | Comedy | Movies\nFrontend Engineer, good at Rust.".to_string(),
                languages: vec!["Rust".to_string(), "TypeScript".to_string()],
            },
        ])
        .unwrap()
        .build()
        .await
        .unwrap();
    let vector_store = InMemoryVectorStore::from_documents(embeddings);
    let index = vector_store.index(embedding_model);

    let agent = client
        .agent("qwen3:30b")
        .temperature(0.0)
        .preamble("You are a helpful assistant. Answer Precisely and concisely.")
        .dynamic_context(2, index) // both profiles are needed to answer the question
        .additional_params(json!({"think": true}))
        .build();

    let mut stream = agent
        .stream_prompt("Who like coding Rust? Also, who is suited for debugging simple Rust code in a cold room?")
        .await;
    let res = stream_to_stdout(&mut stream).await.unwrap();

    println!("\nToken usage response: {usage:?}", usage = res.usage());
    println!("Final text response: {message:?}", message = res.response());
}
