use axum::{
    Router,
    routing::get,
};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::handlers::{ApiDoc, create_task, delete_task, get_task, list_tasks, update_task};
use crate::services::SharedTaskService;

pub fn setup_router(state: SharedTaskService) -> Router {
    let routes = Router::new()
        .route("/tasks", get(list_tasks).post(create_task))
        .route(
            "/tasks/{id}",
            get(get_task).put(update_task).delete(delete_task),
        );

    let swagger = SwaggerUi::new("/swagger-ui")
        .url("/api-docs/openapi.json", ApiDoc::openapi());

    routes
        .merge(swagger)
        .with_state(state)
}
