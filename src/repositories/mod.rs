use crate::errors::AppError;
use crate::models::Task;
use sqlx::PgPool;

#[derive(Clone)]
pub struct TaskRepository {
    pool: PgPool,
}

impl TaskRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<Vec<Task>, AppError> {
        let tasks = sqlx::query_as::<_, Task>("SELECT id, title, completed FROM tasks")
            .fetch_all(&self.pool)
            .await?;

        Ok(tasks)
    }

    pub async fn get_by_id(&self, id: i32) -> Result<Task, AppError> {
        let task = sqlx::query_as::<_, Task>("SELECT id, title, completed FROM tasks WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;

        task.ok_or_else(|| AppError::NotFound(format!("Task with id {} not found", id)))
    }

    pub async fn create(&self, title: String) -> Result<Task, AppError> {
        let task = sqlx::query_as::<_, Task>(
            "INSERT INTO tasks (title, completed) VALUES ($1, false) RETURNING id, title, completed",
        )
        .bind(title)
        .fetch_one(&self.pool)
        .await?;

        Ok(task)
    }

    pub async fn update(&self, id: i32, title: Option<String>, completed: Option<bool>) -> Result<Task, AppError> {
        let task = sqlx::query_as::<_, Task>(
            "UPDATE tasks SET title = COALESCE($1, title), completed = COALESCE($2, completed) WHERE id = $3 RETURNING id, title, completed",
        )
        .bind(title)
        .bind(completed)
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        task.ok_or_else(|| AppError::NotFound(format!("Task with id {} not found", id)))
    }

    pub async fn delete(&self, id: i32) -> Result<(), AppError> {
        let result = sqlx::query("DELETE FROM tasks WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound(format!("Task with id {} not found", id)));
        }

        Ok(())
    }
}
