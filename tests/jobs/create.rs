use super::*;

#[tokio::test]
async fn create_job_ok() -> Result<()> {
    let app = test_app().await;
    let client = Client::new();

    Ok(())
}
