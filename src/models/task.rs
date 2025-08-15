// src/models/task.rs

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Serialize, Deserialize)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

#[derive(Serialize, Deserialize)]
pub struct Comment {
    pub id: u64,
    pub author: String,
    pub content: String,
    // Add other relevant fields
}

#[derive(Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub status: Status,
    pub priority: Priority,
    pub due_date: Option<String>,
    pub assignee: Option<u64>,
    pub comments: Vec<Comment>,
    // Add other relevant fields
}
