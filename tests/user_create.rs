#![allow(unused)]

use reqwest::Client;
use serde_json::json;

use crate::common::fake_utils;

mod common;
use common::Result;

#[tokio::test]
async fn create_user_ok() -> Result<()> {
    let app = common::test_app().await;

    let create_user_req = json!({
        "name":&fake_utils::get_dummy_name(),
        "email":&fake_utils::get_dummy_email(),
        "password":"password"
    });

    let client = Client::new();
    let res = client
        .post(app.get_full_url("/users/create"))
        .json(&create_user_req)
        .send()
        .await?;

    assert_eq!(res.status(), reqwest::StatusCode::OK);
    println!("msg: {:?}", res.text().await);

    app.cleanup().await;
    Ok(())
}

#[tokio::test]
async fn create_user_err_invalid_name() -> Result<()> {
    let app = common::test_app().await;

    let create_user_req = json!({
        "name":"",
        "email":&fake_utils::get_dummy_email(),
        "password":"password"
    });

    let client = Client::new();
    let res = client
        .post(app.get_full_url("/users/create"))
        .json(&create_user_req)
        .send()
        .await?;

    assert_eq!(res.status(), reqwest::StatusCode::BAD_REQUEST);
    println!("msg: {:?}", res.text().await);

    app.cleanup();
    Ok(())
}

#[tokio::test]
async fn create_user_err_invalid_email() -> Result<()> {
    let app = common::test_app().await;

    let create_user_req = json!({
        "name":&fake_utils::get_dummy_name(),
        "email":"aa@@@---",
        "password":"password"
    });

    let client = Client::new();
    let res = client
        .post(app.get_full_url("/users/create"))
        .json(&create_user_req)
        .send()
        .await?;

    assert_eq!(res.status(), reqwest::StatusCode::BAD_REQUEST);
    println!("msg: {:?}", res.text().await);

    app.cleanup();
    Ok(())
}
