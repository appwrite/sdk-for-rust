```rust
use appwrite::Client;
use appwrite::services::Sandboxes;
use appwrite::InputFile;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID
    client.set_key("<YOUR_API_KEY>"); // Your secret API key

    let sandboxes = Sandboxes::new(&client);

    let file = InputFile::from_path("path/to/file.png", None).await?;

    let result = sandboxes.create_file(
        "<SANDBOX_ID>",
        "<PATH>",
        file
    ).await?;

    let _ = result;

    Ok(())
}
```
