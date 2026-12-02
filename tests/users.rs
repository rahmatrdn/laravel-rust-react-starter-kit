use app::http::handlers::{dashboard, users};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn dashboard_renders_for_authenticated_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(dashboard::show)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard");

    Ok(())
}

#[laravel::test]
async fn users_index_renders_users_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(users::index)?)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Users/Index")
        .has("users.data")
        .equals("users.data.0.email", &user.email);

    Ok(())
}

#[laravel::test]
async fn users_can_be_created(app: Application) -> laravel::Result<()> {
    let auth_user = User::factory().create().await?;

    app.post(route!(users::store)?)
        .acting_as(&auth_user)
        .form([
            ("name", "Alice Johnson"),
            ("email", "Alice@Example.com"),
            ("password", "secret123"),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    let created = User::query()
        .filter(User::email.eq("alice@example.com"))
        .first()
        .await?
        .expect("created user should exist");

    assert_eq!(created.name, "Alice Johnson");
    assert!(created.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn users_create_validates_required_fields(app: Application) -> laravel::Result<()> {
    let auth_user = User::factory().create().await?;

    app.post(route!(users::store)?)
        .acting_as(&auth_user)
        .form([("name", ""), ("email", "not-an-email"), ("password", "123")])
        .await
        .assert_invalid(&["name", "email", "password"]);

    Ok(())
}

#[laravel::test]
async fn users_can_be_updated_without_changing_password(app: Application) -> laravel::Result<()> {
    let auth_user = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.put(route!(users::update, &user)?)
        .acting_as(&auth_user)
        .form([
            ("name", "Updated Name"),
            ("email", user.email.as_str()),
            ("password", ""),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_database_has(
        "users",
        json!({
            "id": user.id,
            "name": "Updated Name",
            "email": user.email,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn users_can_be_deleted(app: Application) -> laravel::Result<()> {
    let auth_user = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.delete(route!(users::destroy, &user)?)
        .acting_as(&auth_user)
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_model_missing(&user).await;

    Ok(())
}
