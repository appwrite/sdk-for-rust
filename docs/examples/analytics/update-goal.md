```rust
use appwrite::Client;
use appwrite::services::Analytics;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();
    client.set_endpoint("https://<REGION>.cloud.appwrite.io/v1"); // Your API Endpoint
    client.set_project("<YOUR_PROJECT_ID>"); // Your project ID
    client.set_key("<YOUR_API_KEY>"); // Your secret API key

    let analytics = Analytics::new(&client);

    let result = analytics.update_goal(
        "<PROPERTY_ID>",
        "<GOAL_ID>",
        Some("<NAME>"), // optional
        Some(appwrite::enums::AnalyticsGoalType::Event), // optional
        Some("<EVENT_NAME>"), // optional
        Some("<PAGE_PATH>"), // optional
        Some(vec![]) // optional
    ).await?;

    let _ = result;

    Ok(())
}
```
