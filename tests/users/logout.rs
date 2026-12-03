use super::*;

#[tokio::test]
async fn logout_user_ok() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::builder().cookie_store(true).build()?;
    app.user_login(&client).await?;

    let logout_res = client.get(app.get_full_url("/auth/logout")).send().await?;
    assert_eq!(logout_res.status(), reqwest::StatusCode::OK);
    let token_cookie_after_logout = logout_res
        .cookies()
        .find(|c| c.name() == ACCESS_TOKEN_COOKIE)
        .map(|c| c.value().to_string());
    let logout_cookie = logout_res
        .cookies()
        .find(|c| c.name() == ACCESS_TOKEN_COOKIE)
        .expect("Logout cookie should be present");
    assert_eq!(logout_cookie.value(), "");
    assert_eq!(logout_cookie.max_age(), Some(std::time::Duration::ZERO));
    Ok(())
}

#[tokio::test]
async fn logout_user_fail_user_not_logged_in() -> Result<()> {
    let app = common::test_app().await;
    let client = Client::new();
    let logout_res = client.get(app.get_full_url("/auth/logout")).send().await?;

    // println!("logout_res: {:?}", logout_res.status());
    assert_eq!(logout_res.status(), reqwest::StatusCode::UNAUTHORIZED);
    Ok(())
}
