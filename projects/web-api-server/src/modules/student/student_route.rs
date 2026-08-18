use axum::{
    routing::get,
    Router,
};

use super::student_controller::{
    get_rows_student,
    get_row_student,
    create_student,
    update_student,
    delete_student,
};

pub fn student_route() -> Router {
    Router::new()
        .route(
            "/student",
            get(get_rows_student)
                .post(create_student),
        )
        .route(
            "/student/{id}",
            get(get_row_student)
                .put(update_student)
                .delete(delete_student),
        )
}