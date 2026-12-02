use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::repositories::{CreateUserData, UpdateUserData};
use crate::usecases::UserUsecase;

#[laravel::query]
pub struct UserFilters {
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    pub email: String,
    #[validate(min_length(8))]
    pub password: Option<String>,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let search = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let users = UserUsecase::default().list(search, 10).await?;

    Ok(inertia::render(
        "Users/Index",
        props! {
            users,
            filters => props! {
                search => search.unwrap_or(""),
            },
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("Users/Create", props! {})
}

pub async fn store(Valid(input): Valid<StoreUser>) -> laravel::Result<Redirect> {
    UserUsecase::default()
        .create(CreateUserData {
            name: input.name,
            email: input.email,
            password: input.password,
        })
        .await?;

    inertia::flash("toast", "User created successfully.")?;

    Ok(redirect!(index))
}

pub async fn show(user: User) -> Page {
    inertia::render("Users/Show", props! { user })
}

pub async fn edit(user: User) -> Page {
    inertia::render("Users/Edit", props! { user })
}

pub async fn update(user: User, Valid(input): Valid<UpdateUser>) -> laravel::Result<Redirect> {
    UserUsecase::default()
        .update(
            user,
            UpdateUserData {
                name: input.name,
                email: input.email,
                password: input.password,
            },
        )
        .await?;

    inertia::flash("toast", "User updated successfully.")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: User) -> laravel::Result<Redirect> {
    UserUsecase::default().delete(user).await?;

    inertia::flash("toast", "User deleted successfully.")?;

    Ok(redirect!(index))
}
