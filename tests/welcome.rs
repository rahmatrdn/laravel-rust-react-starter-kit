use laravel::testing::prelude::*;

#[laravel::test]
async fn the_root_route_redirects_guests_to_login(app: Application) {
    app.get("/").await.assert_redirect_to("/login");
}
