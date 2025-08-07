use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Priority {
    Low,
    Medium,
    High,
    Critical,
}

impl Priority {
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "medium" | "med" | "m" => Ok(Priority::Medium),
            "high" | "h" => Ok(Priority::High),
            "critical" | "crit" | "c" => Ok(Priority::Critical),
            _ => Err(format!("Invalid priority: {}", s)),
        }
    }
    
    pub fn to_string(&self) -> &'static str {
        match self {
            Priority::Low => "Low",
            Priority::Medium => "Medium",
            Priority::High => "High",
            Priority::Critical => "Critical",
        }
    }
    
    pub fn color(&self) -> &'static str {
        match self {
            Priority::Low => "green",
            Priority::Medium => "yellow",
            Priority::High => "red",
            Priority::Critical => "magenta",
        }
    }
    
    pub fn numeric_value(&self) -> u8 {
        match self {
            Priority::Low => 1,
            Priority::Medium => 2,
            Priority::High => 3,
            Priority::Critical => 4,
        }
    }
}

impl PartialOrd for Priority {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.numeric_value().cmp(&other.numeric_value()))
    }
}

impl Ord for Priority {
    fn cmp(&self, other: &Self) -> Ordering {
        self.numeric_value().cmp(&other.numeric_value())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub priority: Priority,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deadline: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub is_completed: bool,
}

impl Task {
    pub fn new(
        title: String,
        description: Option<String>,
        priority: Priority,
        tags: Vec<String>,
        deadline: Option<DateTime<Utc>>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            description,
            priority,
            tags,
            created_at: now,
            updated_at: now,
            deadline,
            completed_at: None,
            is_completed: false,
        }
    }
    
    pub fn complete(&mut self) {
        self.is_completed = true;
        self.completed_at = Some(Utc::now());
        self.updated_at = Utc::now();
    }
    
    pub fn is_overdue(&self) -> bool {
        if let Some(deadline) = self.deadline {
            !self.is_completed && Utc::now() > deadline
        } else {
            false
        }
    }
    
    pub fn days_until_deadline(&self) -> Option<i64> {
        self.deadline.map(|deadline| {
            let now = Utc::now();
            let duration = deadline - now;
            duration.num_days()
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStats {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub pending_tasks: usize,
    pub overdue_tasks: usize,
    pub completion_rate: f64,
    pub tasks_by_priority: HashMap<Priority, usize>,
    pub tasks_by_tag: HashMap<String, usize>,
}

impl TaskStats {
    pub fn from_tasks(tasks: &[Task]) -> Self {
        let total_tasks = tasks.len();
        let completed_tasks = tasks.iter().filter(|t| t.is_completed).count();
        let pending_tasks = total_tasks - completed_tasks;
        let overdue_tasks = tasks.iter().filter(|t| t.is_overdue()).count();
        let completion_rate = if total_tasks > 0 {
            completed_tasks as f64 / total_tasks as f64 * 100.0
        } else {
            0.0
        };
        
        let mut tasks_by_priority = HashMap::new();
        for task in tasks {
            *tasks_by_priority.entry(task.priority.clone()).or_insert(0) += 1;
        }
        
        let mut tasks_by_tag = HashMap::new();
        for task in tasks {
            for tag in &task.tags {
                *tasks_by_tag.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        
        Self {
            total_tasks,
            completed_tasks,
            pending_tasks,
            overdue_tasks,
            completion_rate,
            tasks_by_priority,
            tasks_by_tag,
        }
    }
}

#[derive(Debug, Clone)]
pub enum TaskFilter {
    All,
    Pending,
    Completed,
    Overdue,
    ByPriority(Priority),
    ByTag(String),
    ByDeadline(DateTime<Utc>),
}

#[derive(Debug, Clone)]
pub enum TaskSort {
    CreatedAt,
    UpdatedAt,
    Priority,
    Deadline,
    Title,
    Completion,
} 