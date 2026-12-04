use uuid::Uuid;

use super::*;

#[tokio::test]
async fn get_job_ok() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;

    // Create a job first
    let create_request = get_default_create_job_input();
    let create_response = client
        .post(app.get_full_url("/jobs"))
        .json(&create_request)
        .send()
        .await?;
    assert_eq!(create_response.status(), axum::http::StatusCode::OK);
    let create_response_body: CreateJobResponse = create_response.json().await?;
    let job_id = create_response_body.job_id;

    // Now, get the job by ID
    let get_response = client
        .get(app.get_full_url(&format!("/jobs/{}", job_id)))
        .send()
        .await?;
    assert_eq!(get_response.status(), axum::http::StatusCode::OK);
    let get_response_body: JobResponse = get_response.json().await?;
    println!("Get response body: {:?}", get_response_body);
    assert_eq!(get_response_body.job_id, job_id);
    Ok(())
}

#[tokio::test]
async fn get_job_fail_not_found() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;

    // Attempt to get a job with a random UUID that doesn't exist
    let random_job_id = Uuid::new_v4();
    let get_response = client
        .get(app.get_full_url(&format!("/jobs/{}", random_job_id)))
        .send()
        .await?;
    // println!("Get response status: {:?}", get_response.status());
    assert_eq!(get_response.status(), axum::http::StatusCode::NOT_FOUND);
    // println!("Get response body: {:?}", get_response.text().await?);
    Ok(())
}

#[tokio::test]
async fn get_job_fail_unauthorized() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;

    // Attempt to get a job without logging in
    let random_job_id = Uuid::new_v4();
    let get_response = client
        .get(app.get_full_url(&format!("/jobs/{}", random_job_id)))
        .send()
        .await?;
    assert_eq!(get_response.status(), axum::http::StatusCode::UNAUTHORIZED);
    // println!("Get response status: {:?}", get_response.status());
    // println!("Get response body: {:?}", get_response.text().await?);
    Ok(())
}

#[tokio::test]
async fn get_job_fail_invalid_job_id() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;

    // Attempt to get a job with an invalid UUID format
    let invalid_job_id = "invalid-uuid-format";
    let get_response = client
        .get(app.get_full_url(&format!("/jobs/{}", invalid_job_id)))
        .send()
        .await?;
    assert_eq!(get_response.status(), axum::http::StatusCode::BAD_REQUEST);
    // println!("Get response status: {:?}", get_response.status());
    // println!("Get response body: {:?}", get_response.text().await?);
    Ok(())
}

#[tokio::test]
async fn get_jobs_ok() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;
    // Create a job first
    {
        let create_request1 = get_default_create_job_input();
        let create_response1 = client
            .post(app.get_full_url("/jobs"))
            .json(&create_request1)
            .send()
            .await?;
        assert_eq!(create_response1.status(), axum::http::StatusCode::OK);

        let create_request2 = get_default_create_job_input();
        let create_response2 = client
            .post(app.get_full_url("/jobs"))
            .json(&create_request2)
            .send()
            .await?;
        assert_eq!(create_response2.status(), axum::http::StatusCode::OK);
    }

    // Now, get the list of jobs
    let get_response = client.get(app.get_full_url("/jobs")).send().await?;
    assert_eq!(get_response.status(), axum::http::StatusCode::OK);
    let get_response_body: Vec<JobResponse> = get_response.json().await?;
    assert!(get_response_body.len() == 2); // At least the two jobs we just created
    // println!("Get jobs response body: {:?}", get_response_body);
    // assert!(!get_response_body.jobs.is_empty());
    Ok(())
}

#[tokio::test]
async fn get_jobs_fail_unauthorized() -> Result<()> {
    let app = test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    // Attempt to get jobs without logging in
    let get_response = client.get(app.get_full_url("/jobs")).send().await?;
    assert_eq!(get_response.status(), axum::http::StatusCode::UNAUTHORIZED);
    // println!("Get response status: {:?}", get_response.status());
    // println!("Get response body: {:?}", get_response.text().await?);
    Ok(())
}
