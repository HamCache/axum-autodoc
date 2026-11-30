use super::errors::RepoError;
use super::user::{Email, Page, User, UserId};
use async_trait::async_trait;

#[async_trait]
pub trait UserRepo: Send + Sync {
    async fn list(&self, page: Page) -> Result<Vec<User>, RepoError>;
    async fn find(&self, id: UserId) -> Result<Option<User>, RepoError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepoError>;
    async fn save(&self, user: User) -> Result<(), RepoError>;
    async fn delete(&self, id: UserId) -> Result<bool, RepoError>;
}
