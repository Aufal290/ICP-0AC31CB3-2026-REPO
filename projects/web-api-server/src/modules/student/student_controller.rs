use axum::{
    extract::Path,
    Json,
};

use super::student_model::Student;

pub async fn get_rows_student() -> Json<Vec<Student>> {
    Json(vec![])
}

pub async fn get_row_student(
    Path(id): Path<u32>,
) -> String {
    format!("Student ID: {}", id)
}

pub async fn create_student(
    Json(student): Json<Student>,
) -> Json<Student> {
    Json(student)
}

pub async fn update_student(
    Path(id): Path<u32>,
    Json(student): Json<Student>,
) -> Json<Student> {
    println!("Updating student ID: {}", id);

    Json(student)
}

pub async fn delete_student(
    Path(id): Path<u32>,
) -> String {
    format!("Student ID {} deleted", id)
}