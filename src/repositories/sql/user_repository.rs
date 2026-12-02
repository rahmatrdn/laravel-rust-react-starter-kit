use laravel::model::{create, update};
use laravel::pagination::Paginator;

use crate::models::User;
use crate::repositories::user_repository::{CreateUserData, UpdateUserData, UserRepository};

#[derive(Debug, Default, Clone, Copy)]
pub struct SqlUserRepository;

impl UserRepository for SqlUserRepository {
    async fn paginate(&self, search: Option<&str>, per_page: u64) -> laravel::Result<Paginator<User>> {
        let mut query = User::query();

        if let Some(term) = search {
            query = query.filter(User::name.contains(term) | User::email.contains(term));
        }

        query.order_by(User::id.desc()).paginate(per_page).await
    }

    async fn create(&self, data: CreateUserData) -> laravel::Result<User> {
        create!(User {
            name: &data.name,
            email: &data.email,
            email_verified_at: laravel::now(),
            password: &data.password,
        })
        .await
    }

    async fn update(&self, mut user: User, data: UpdateUserData) -> laravel::Result<User> {
        update!(user {
            name: &data.name,
            email: &data.email,
        })
        .await?;

        if let Some(password) = data.password {
            update!(user { password }).await?;
        }

        Ok(user)
    }

    async fn delete(&self, user: User) -> laravel::Result<()> {
        user.delete().await
    }
}
