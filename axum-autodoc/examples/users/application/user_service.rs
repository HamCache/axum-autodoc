use crate::domain::{
    Email, EmailTaken, InvalidEmail, InvalidName, Name, Page, RepoError, User, UserId,
    UserNotFound, UserRepo,
};
use chrono::Utc;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ListUsersError {
    #[error(transparent)]
    Repo(#[from] RepoError),
}

#[derive(Debug, Error)]
pub enum FindUserError {
    #[error(transparent)]
    NotFound(#[from] UserNotFound),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

#[derive(Debug, Error)]
pub enum CreateUserError {
    #[error(transparent)]
    InvalidName(#[from] InvalidName),
    #[error(transparent)]
    InvalidEmail(#[from] InvalidEmail),
    #[error(transparent)]
    EmailTaken(#[from] EmailTaken),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

#[derive(Debug, Error)]
pub enum DeleteUserError {
    #[error(transparent)]
    NotFound(#[from] UserNotFound),
    #[error(transparent)]
    Repo(#[from] RepoError),
}

#[derive(Debug, Clone)]
pub struct CreateUser {
    pub name: String,
    pub email: String,
}

#[derive(Clone)]
pub struct UserService {
    repo: Arc<dyn UserRepo>,
}

impl std::fmt::Debug for UserService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UserService").finish_non_exhaustive()
    }
}

impl UserService {
    pub fn new(repo: Arc<dyn UserRepo>) -> Self {
        Self { repo }
    }

    pub async fn list_users(&self, page: Page) -> Result<Vec<User>, ListUsersError> {
        Ok(self.repo.list(page).await?)
    }

    pub async fn find_user(&self, id: UserId) -> Result<User, FindUserError> {
        Ok(self.repo.find(id).await?.ok_or(UserNotFound(id))?)
    }

    pub async fn create_user(&self, input: CreateUser) -> Result<User, CreateUserError> {
        let name = Name::try_new(&input.name)?;
        let email = Email::try_new(&input.email)?;
        if self.repo.find_by_email(&email).await?.is_some() {
            return Err(EmailTaken(email.as_str().to_string()).into());
        }
        let user = User {
            id: UserId::generate(),
            name,
            email,
            created_at: Utc::now(),
        };
        self.repo.save(user.clone()).await?;
        Ok(user)
    }

    pub async fn delete_user(&self, id: UserId) -> Result<(), DeleteUserError> {
        if !self.repo.delete(id).await? {
            return Err(UserNotFound(id).into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::InMemoryUserRepo;
    use async_trait::async_trait;

    struct BrokenRepo;

    #[async_trait]
    impl UserRepo for BrokenRepo {
        async fn list(&self, _: Page) -> Result<Vec<User>, RepoError> {
            Err(RepoError("down".into()))
        }
        async fn find(&self, _: UserId) -> Result<Option<User>, RepoError> {
            Err(RepoError("down".into()))
        }
        async fn find_by_email(&self, _: &Email) -> Result<Option<User>, RepoError> {
            Err(RepoError("down".into()))
        }
        async fn save(&self, _: User) -> Result<(), RepoError> {
            Err(RepoError("down".into()))
        }
        async fn delete(&self, _: UserId) -> Result<bool, RepoError> {
            Err(RepoError("down".into()))
        }
    }

    fn service() -> UserService {
        UserService::new(Arc::new(InMemoryUserRepo::default()))
    }

    fn broken() -> UserService {
        UserService::new(Arc::new(BrokenRepo))
    }

    fn ann() -> CreateUser {
        CreateUser {
            name: "Ann".into(),
            email: "ann@example.com".into(),
        }
    }

    #[tokio::test]
    async fn create_user_succeeds() {
        let user = service().create_user(ann()).await.unwrap();
        assert_eq!(user.name.as_str(), "Ann");
    }

    #[tokio::test]
    async fn create_user_rejects_invalid_name() {
        let input = CreateUser {
            name: " ".into(),
            ..ann()
        };
        let result = service().create_user(input).await;
        assert!(matches!(result, Err(CreateUserError::InvalidName(_))));
    }

    #[tokio::test]
    async fn create_user_rejects_invalid_email() {
        let input = CreateUser {
            email: "nope".into(),
            ..ann()
        };
        let result = service().create_user(input).await;
        assert!(matches!(result, Err(CreateUserError::InvalidEmail(_))));
    }

    #[tokio::test]
    async fn create_user_rejects_taken_email() {
        let service = service();
        service.create_user(ann()).await.unwrap();
        let result = service.create_user(ann()).await;
        assert!(matches!(result, Err(CreateUserError::EmailTaken(_))));
    }

    #[tokio::test]
    async fn create_user_reports_repo_errors() {
        let result = broken().create_user(ann()).await;
        assert!(matches!(result, Err(CreateUserError::Repo(_))));
    }

    #[tokio::test]
    async fn list_users_pages_results() {
        let service = service();
        service.create_user(ann()).await.unwrap();
        let users = service.list_users(Page::new(None, None)).await.unwrap();
        assert_eq!(users.len(), 1);
        let empty = service.list_users(Page::new(Some(2), None)).await.unwrap();
        assert_eq!(empty, Vec::new());
    }

    #[tokio::test]
    async fn list_users_reports_repo_errors() {
        let result = broken().list_users(Page::new(None, None)).await;
        assert!(matches!(result, Err(ListUsersError::Repo(_))));
    }

    #[tokio::test]
    async fn find_user_succeeds() {
        let service = service();
        let user = service.create_user(ann()).await.unwrap();
        assert_eq!(service.find_user(user.id).await.unwrap(), user);
    }

    #[tokio::test]
    async fn find_user_reports_not_found() {
        let result = service().find_user(UserId::generate()).await;
        assert!(matches!(result, Err(FindUserError::NotFound(_))));
    }

    #[tokio::test]
    async fn find_user_reports_repo_errors() {
        let result = broken().find_user(UserId::generate()).await;
        assert!(matches!(result, Err(FindUserError::Repo(_))));
    }

    #[tokio::test]
    async fn delete_user_succeeds() {
        let service = service();
        let user = service.create_user(ann()).await.unwrap();
        service.delete_user(user.id).await.unwrap();
        assert!(matches!(
            service.find_user(user.id).await,
            Err(FindUserError::NotFound(_))
        ));
    }

    #[tokio::test]
    async fn delete_user_reports_not_found() {
        let result = service().delete_user(UserId::generate()).await;
        assert!(matches!(result, Err(DeleteUserError::NotFound(_))));
    }

    #[tokio::test]
    async fn delete_user_reports_repo_errors() {
        let result = broken().delete_user(UserId::generate()).await;
        assert!(matches!(result, Err(DeleteUserError::Repo(_))));
    }
}
