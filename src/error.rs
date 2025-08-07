use thiserror::Error;

#[derive(Error, Debug)]
pub enum TaskMasterError {
    #[error("Storage error: {0}")]
    Storage(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Task not found: {id}")]
    TaskNotFound { id: String },
    
    #[error("Invalid priority: {priority}")]
    InvalidPriority { priority: String },
    
    #[error("Invalid date format: {date}")]
    InvalidDate { date: String },
    
    #[error("Task validation error: {0}")]
    Validation(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
} 