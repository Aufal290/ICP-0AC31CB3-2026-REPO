pub mod student;
pub mod billing;
pub mod payment;
pub mod user;

use axum::Router;
use student::student_route::student_route;

pub fn route() -> Router {
    Router::new()
        .merge(student_route())
}