use axum::{Json, extract::{Path, State}};
use utoipa::OpenApi;

use crate::errors::AppError;
use crate::models::{CreateTaskRequest, Task, UpdateTaskRequest};
use crate::services::SharedTaskService;

#[utoipa::path(
    get,
    path = "/tasks",
    responses(
        (status = 200, description = "List of all tasks", body = Vec<Task>),
        (status = 500, description = "Internal server error", body = crate::errors::ErrorResponse)
    ),
    tag = "tasks"
)]
pub async fn list_tasks(
    State(service): State<SharedTaskService>,
) -> Result<Json<Vec<Task>>, AppError> {
    let tasks = service.list_tasks().await?;
    Ok(Json(tasks))
}

#[utoipa::path(
    get,
    path = "/tasks/{id}",
    params(
        ("id" = i32, Path, description = "Task ID")
    ),
    responses(
        (status = 200, description = "Task found", body = Task),
        (status = 404, description = "Task not found", body = crate::errors::ErrorResponse),
        (status = 500, description = "Internal server error", body = crate::errors::ErrorResponse)
    ),
    tag = "tasks"
)]
pub async fn get_task(
    State(service): State<SharedTaskService>,
    Path(id): Path<i32>,
) -> Result<Json<Task>, AppError> {
    let task = service.get_task(id).await?;
    Ok(Json(task))
}

#[utoipa::path(
    post,
    path = "/tasks",
    request_body = CreateTaskRequest,
    responses(
        (status = 201, description = "Task created", body = Task),
        (status = 400, description = "Bad request", body = crate::errors::ErrorResponse),
        (status = 500, description = "Internal server error", body = crate::errors::ErrorResponse)
    ),
    tag = "tasks"
)]
pub async fn create_task(
    State(service): State<SharedTaskService>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<(axum::http::StatusCode, Json<Task>), AppError> {
    let task = service.create_task(payload).await?;
    Ok((axum::http::StatusCode::CREATED, Json(task)))
}

#[utoipa::path(
    put,
    path = "/tasks/{id}",
    params(
        ("id" = i32, Path, description = "Task ID")
    ),
    request_body = UpdateTaskRequest,
    responses(
        (status = 200, description = "Task updated", body = Task),
        (status = 400, description = "Bad request", body = crate::errors::ErrorResponse),
        (status = 404, description = "Task not found", body = crate::errors::ErrorResponse),
        (status = 500, description = "Internal server error", body = crate::errors::ErrorResponse)
    ),
    tag = "tasks"
)]
pub async fn update_task(
    State(service): State<SharedTaskService>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, AppError> {
    let task = service.update_task(id, payload).await?;
    Ok(Json(task))
}

#[utoipa::path(
    delete,
    path = "/tasks/{id}",
    params(
        ("id" = i32, Path, description = "Task ID")
    ),
    responses(
        (status = 204, description = "Task deleted"),
        (status = 404, description = "Task not found", body = crate::errors::ErrorResponse),
        (status = 500, description = "Internal server error", body = crate::errors::ErrorResponse)
    ),
    tag = "tasks"
)]
pub async fn delete_task(
    State(service): State<SharedTaskService>,
    Path(id): Path<i32>,
) -> Result<axum::http::StatusCode, AppError> {
    service.delete_task(id).await?;
    Ok(axum::http::StatusCode::NO_CONTENT)
}

#[derive(OpenApi)]
#[openapi(
    info(title = "API Rust", version = "0.1.0", description = "REST API documentation"),
    paths(list_tasks, get_task, create_task, update_task, delete_task)
)]
pub struct ApiDoc;
