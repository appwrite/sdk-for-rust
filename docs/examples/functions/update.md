```rust
use appwrite::Client;
use appwrite::services::Functions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID
    client.set_key("<YOUR_API_KEY>"); // Your secret API key

    let functions = Functions::new(&client);

    let result = functions.update(
        "<FUNCTION_ID>",
        "<NAME>",
        Some(appwrite::enums::Runtime::Node145), // optional
        Some(vec!["any".into()]), // optional
        Some(vec![]), // optional
        Some("0 0 * * *"), // optional
        Some(1), // optional
        Some(false), // optional
        Some(false), // optional
        Some("<ENTRYPOINT>"), // optional
        Some("<COMMANDS>"), // optional
        Some(vec![appwrite::enums::ProjectKeyScopes::ProjectRead]), // optional
        Some("<INSTALLATION_ID>"), // optional
        Some("<PROVIDER_REPOSITORY_ID>"), // optional
        Some("<PROVIDER_BRANCH>"), // optional
        Some(false), // optional
        Some("<PROVIDER_ROOT_DIRECTORY>"), // optional
        Some(vec![]), // optional
        Some(vec![]), // optional
        Some("s-1vcpu-512mb"), // optional
        Some("s-1vcpu-512mb"), // optional
        Some(0), // optional
        Some(0), // optional
        Some("<DESCRIPTION>"), // optional
        Some(false), // optional
        Some(false), // optional
        Some(false), // optional
        None, // optional
        Some(false) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
