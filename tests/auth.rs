use app::http::handlers::{dashboard, passwords, registrations, sessions};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    app.get(route!(dashboard::show)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.get("/users").await.assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn login_page_renders(app: Application) -> laravel::Result<()> {
    app.get(route!(sessions::create)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/Login");

    Ok(())
}

#[laravel::test]
async fn users_can_login_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_login_with_invalid_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "New User"),
            ("email", "newuser@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({
            "name": "New User",
            "email": "newuser@example.com",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_logout(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(sessions::destroy)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn guests_cannot_view_forgot_password_page(app: Application) -> laravel::Result<()> {
    app.get(route!(passwords::edit)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_view_forgot_password_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(passwords::edit)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ForgotPassword");

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_update_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(passwords::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-secret-123"),
            ("password_confirmation", "new-secret-123"),
        ])
        .await
        .assert_redirect_to(route!(passwords::edit)?)
        .assert_valid(&["current_password", "password"]);

    app.post(route!(sessions::destroy)?)
        .acting_as(&user)
        .await
        .assert_guest();

    app.post(route!(sessions::store)?)
        .form([("email", user.email.as_str()), ("password", "new-secret-123")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn password_update_requires_matching_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(passwords::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-secret-123"),
            ("password_confirmation", "new-secret-123"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn password_update_requires_matching_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put(route!(passwords::update)?)
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-secret-123"),
            ("password_confirmation", "different-secret"),
        ])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}
