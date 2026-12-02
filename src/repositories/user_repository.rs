use std::future::Future;

use laravel::pagination::Paginator;

use crate::models::User;

pub struct CreateUserData {
    pub name: String,
    pub email: String,
    pub password: String,
}

pub struct UpdateUserData {
    pub name: String,
    pub email: String,
    pub password: Option<String>,
}

pub trait UserRepository: Send + Sync {
    fn paginate(
        &self,
        search: Option<&str>,
        per_page: u64,
    ) -> impl Future<Output = laravel::Result<Paginator<User>>> + Send;

    fn create(&self, data: CreateUserData) -> impl Future<Output = laravel::Result<User>> + Send;

    fn update(&self, user: User, data: UpdateUserData) -> impl Future<Output = laravel::Result<User>> + Send;

    fn delete(&self, user: User) -> impl Future<Output = laravel::Result<()>> + Send;
}
