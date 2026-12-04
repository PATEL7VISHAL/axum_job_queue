use job_queue::auth::ACCESS_TOKEN_COOKIE;

use super::*;

#[tokio::test]
async fn create_job_ok() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;

    let request = CreateJobRequest {
        job_type: "test_job".to_string(),
        payload: JobPayload {
            to: "xyz@example.com".to_string(),
            message: "Hello, this is a test job.".to_string(),
            retries: 3,
        },
    };

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    // let response_body: CreateJobResponse = response.json().await?;
    // println!("Response body: {:?}", response_body);
    Ok(())
}

#[tokio::test]
async fn create_job_fail_unauthorized() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;

    let request = CreateJobRequest {
        job_type: "test_job".to_string(),
        payload: JobPayload {
            to: "xyz@example.com".to_string(),
            message: "Hello, this is a test job.".to_string(),
            retries: 3,
        },
    };

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::UNAUTHORIZED);
    println!("respones: {:?}", response.text().await?);
    Ok(())
}

#[tokio::test]
async fn create_job_fail_invalid_job_type() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;
    // Invalid job type: empty string
    let mut request = get_default_create_job_input();
    request.job_type = "".to_string(); // Invalid job type (empty string)

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    // println!("respones: {:?}", response.text().await?);
    Ok(())
}

#[tokio::test]
async fn create_job_fail_invalid_payload_to_field() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;
    // Invalid payload: missing/wrong 'to' field
    let mut request = get_default_create_job_input();
    request.payload.to = "".to_string(); // Invalid payload (empty 'to' field)

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    // println!("respones: {:?}", response.text().await?);
    Ok(())
}

#[tokio::test]
async fn create_job_fail_invalid_payload_message_field() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;
    // Invalid payload: negative 'retries' field
    let mut request = get_default_create_job_input();
    request.payload.message = "".to_string(); // Invalid payload (empty 'message' field)

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    // println!("respones: {:?}", response.text().await?);
    Ok(())
}

#[tokio::test]
async fn create_job_fail_invalid_payload_retires_field() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;
    // Invalid payload: negative 'retries' field
    let mut request = get_default_create_job_input();
    request.payload.retries = -1; // Invalid payload (negative 'retries' field)

    let response = client
        .post(app.get_full_url("/jobs"))
        .json(&request)
        .send()
        .await?;
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    // println!("respones: {:?}", response.text().await?);
    Ok(())
}
