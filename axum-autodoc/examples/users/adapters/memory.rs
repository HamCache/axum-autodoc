use crate::domain::{Email, Page, RepoError, User, UserId, UserRepo};
use async_trait::async_trait;
use std::sync::RwLock;

#[derive(Debug, Default)]
pub struct InMemoryUserRepo {
    users: RwLock<Vec<User>>,
}

fn poisoned<T>(_: T) -> RepoError {
    RepoError("user store lock poisoned".to_string())
}

#[async_trait]
impl UserRepo for InMemoryUserRepo {
    async fn list(&self, page: Page) -> Result<Vec<User>, RepoError> {
        let users = self.users.read().map_err(poisoned)?;
        Ok(users
            .iter()
            .skip(page.offset())
            .take(page.size as usize)
            .cloned()
            .collect())
    }

    async fn find(&self, id: UserId) -> Result<Option<User>, RepoError> {
        let users = self.users.read().map_err(poisoned)?;
        Ok(users.iter().find(|u| u.id == id).cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, RepoError> {
        let users = self.users.read().map_err(poisoned)?;
        Ok(users.iter().find(|u| &u.email == email).cloned())
    }

    async fn save(&self, user: User) -> Result<(), RepoError> {
        let mut users = self.users.write().map_err(poisoned)?;
        users.retain(|u| u.id != user.id);
        users.push(user);
        Ok(())
    }

    async fn delete(&self, id: UserId) -> Result<bool, RepoError> {
        let mut users = self.users.write().map_err(poisoned)?;
        let before = users.len();
        users.retain(|u| u.id != id);
        Ok(users.len() != before)
    }
}
