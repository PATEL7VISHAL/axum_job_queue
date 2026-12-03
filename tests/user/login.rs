use crate::common;
use common::{CreateUserResponse, LoginUserResponse, Result, fake_utils};
use job_queue::auth::ACCESS_TOKEN_COOKIE;
use reqwest::Client;
use serde_json::json;

#[tokio::test]
async fn login_user_ok() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let login_user_req = json!({
        "email":&app.user.email,
        "password":app.user_pwd
    });

    let login_res = client
        .post(app.get_full_url("/auth/login"))
        .json(&login_user_req)
        .send()
        .await?;
    let headers = login_res
        .headers()
        .get(axum::http::header::SET_COOKIE)
        .map(|v| v.to_str().unwrap().to_string());

    let cookie = login_res
        .cookies()
        .find(|c| c.name() == ACCESS_TOKEN_COOKIE)
        .map(|c| c.value().to_string());
    assert_eq!(login_res.status(), reqwest::StatusCode::OK);
    assert!(headers.is_some() && cookie.is_some());
    let parse_login_res = login_res.json::<LoginUserResponse>().await?;
    println!(
        "login_res: {:?} | cookie_token: {}",
        parse_login_res,
        cookie.unwrap()
    );
    Ok(())
}

#[tokio::test]
async fn login_user_fail_invalid_pwd() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let login_user_req = json!({
        "email":&app.user.email,
        "password":"invalid_password"
    });

    let login_res = client
        .post(app.get_full_url("/auth/login"))
        .json(&login_user_req)
        .send()
        .await?;
    assert_eq!(login_res.status(), reqwest::StatusCode::UNAUTHORIZED);
    // println!("login_res: {:?}", login_res.text().await?);
    Ok(())
}

#[tokio::test]
async fn login_user_fail_invalid_password() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let login_user_req = json!({
        "email":app.user.email,
        "password":""
    });

    let login_res = client
        .post(app.get_full_url("/auth/login"))
        .json(&login_user_req)
        .send()
        .await?;
    assert_eq!(login_res.status(), reqwest::StatusCode::BAD_REQUEST);
    println!("login_res: {:?}", login_res.text().await?);
    Ok(())
}

#[tokio::test]
async fn login_user_fail_invalid_email_format() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let login_user_req = json!({
        "email":"invalid_email_format",
        "password":"invalid_password"
    });

    let login_res = client
        .post(app.get_full_url("/auth/login"))
        .json(&login_user_req)
        .send()
        .await?;
    assert_eq!(login_res.status(), reqwest::StatusCode::BAD_REQUEST);
    // println!("login_res: {:?}", login_res.text().await?);
    Ok(())
}

#[tokio::test]
async fn login_user_fail_user_not_found() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let login_user_req = json!({
        "email":"other@xyz.com",
        "password":"invalid_password"
    });

    let login_res = client
        .post(app.get_full_url("/auth/login"))
        .json(&login_user_req)
        .send()
        .await?;
    assert_eq!(login_res.status(), reqwest::StatusCode::UNAUTHORIZED);
    // println!("login_res: {:?}", login_res.text().await?);
    Ok(())
}
