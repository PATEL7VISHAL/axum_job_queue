#![allow(unused)]

use job_queue::models::{DbBmc, users::User};
use reqwest::Client;
use serde_json::json;
use sqlx::Executor;

use crate::common;
use crate::common::{CreateUserResponse, Result, fake_utils};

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
    let parse_res = res.json::<CreateUserResponse>().await?;
    println!("parse_res: {:?}", parse_res);

    let fx_res = app
        .get_pool()
        .execute(
            format!(
                r#"select * from {} where id='{}'"#,
                User::TABLE,
                parse_res.user_id
            )
            .as_str(),
        )
        .await?;
    assert_eq!(fx_res.rows_affected(), 1);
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

#[tokio::test]
async fn create_user_err_invalid_password() -> Result<()> {
    let app = common::test_app().await;
    let create_user_req = json!({
        "name":fake_utils::get_dummy_name(),
        "email":fake_utils::get_dummy_email(),
        "password":""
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
async fn create_user_err_duplicate_email() -> Result<()> {
    let app = common::test_app().await;
    let create_user_req = json!({
        "name":fake_utils::get_dummy_name(),
        "email":app.user.email,
        "password":"password"
    });

    let client = Client::new();
    let res = client
        .post(app.get_full_url("/users/create"))
        .json(&create_user_req)
        .send()
        .await?;
    assert_eq!(res.status(), reqwest::StatusCode::BAD_REQUEST);
    // println!("msg: {:?}", res.text().await);
    Ok(())
}
