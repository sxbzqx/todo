use crate::errors::AppError;
use crate::models::{CreateTaskRequest, Task, UpdateTaskRequest};
use crate::repositories::TaskRepository;
use std::sync::Arc;

pub type SharedTaskService = Arc<TaskService>;

pub struct TaskService {
    repository: TaskRepository,
}

impl TaskService {
    pub fn new(repository: TaskRepository) -> Self {
        Self { repository }
    }

    pub fn shared(self) -> SharedTaskService {
        Arc::new(self)
    }

    pub async fn list_tasks(&self) -> Result<Vec<Task>, AppError> {
        self.repository.get_all().await
    }

    pub async fn get_task(&self, id: i32) -> Result<Task, AppError> {
        self.repository.get_by_id(id).await
    }

    pub async fn create_task(&self, request: CreateTaskRequest) -> Result<Task, AppError> {
        if request.title.trim().is_empty() {
            return Err(AppError::BadRequest("Title cannot be empty".to_string()));
        }

        self.repository.create(request.title).await
    }

    pub async fn update_task(
        &self,
        id: i32,
        request: UpdateTaskRequest,
    ) -> Result<Task, AppError> {
        self.repository.update(id, request.title, request.completed).await
    }

    pub async fn delete_task(&self, id: i32) -> Result<(), AppError> {
        self.repository.delete(id).await
    }
}

impl Clone for TaskService {
    fn clone(&self) -> Self {
        Self {
            repository: self.repository.clone(),
        }
    }
}
