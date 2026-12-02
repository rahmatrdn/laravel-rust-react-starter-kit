use laravel::pagination::Paginator;

use crate::models::User;
use crate::repositories::{CreateUserData, SqlUserRepository, UpdateUserData, UserRepository};

#[derive(Debug, Clone, Copy)]
pub struct UserUsecase<R: UserRepository = SqlUserRepository> {
    repository: R,
}

impl Default for UserUsecase<SqlUserRepository> {
    fn default() -> Self {
        Self::new(SqlUserRepository)
    }
}

impl<R: UserRepository> UserUsecase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn list(&self, search: Option<&str>, per_page: u64) -> laravel::Result<Paginator<User>> {
        let term = search.map(str::trim).filter(|s| !s.is_empty());

        self.repository.paginate(term, per_page).await
    }

    pub async fn create(&self, data: CreateUserData) -> laravel::Result<User> {
        self.repository.create(data).await
    }

    pub async fn update(&self, user: User, data: UpdateUserData) -> laravel::Result<User> {
        self.repository.update(user, data).await
    }

    pub async fn delete(&self, user: User) -> laravel::Result<()> {
        self.repository.delete(user).await
    }
}
