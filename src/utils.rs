use chrono::{DateTime, NaiveDateTime, Utc};
use colored::*;
use crate::models::{Priority, Task, TaskFilter, TaskSort};

pub fn parse_deadline(deadline_str: &str) -> Result<DateTime<Utc>, String> {
    // Versuche verschiedene Datumsformate
    let formats = [
        "%Y-%m-%d %H:%M",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d",
        "%d.%m.%Y %H:%M",
        "%d.%m.%Y",
    ];
    
    for format in &formats {
        if let Ok(naive) = NaiveDateTime::parse_from_str(deadline_str, format) {
            return Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc));
        }
    }
    
    // Wenn nur Datum ohne Zeit, setze Zeit auf 23:59
    for format in &["%Y-%m-%d", "%d.%m.%Y"] {
        if let Ok(naive_date) = NaiveDateTime::parse_from_str(&format!("{} 23:59", deadline_str), &format!("{} %H:%M", format)) {
            return Ok(DateTime::<Utc>::from_naive_utc_and_offset(naive_date, Utc));
        }
    }
    
    Err(format!("Could not parse deadline: {}", deadline_str))
}

pub fn format_deadline(deadline: &DateTime<Utc>) -> String {
    deadline.format("%Y-%m-%d %H:%M").to_string()
}

pub fn format_relative_time(datetime: &DateTime<Utc>) -> String {
    let now = Utc::now();
    let duration = now.signed_duration_since(*datetime);
    
    if duration.num_days() > 0 {
        format!("{}d ago", duration.num_days())
    } else if duration.num_hours() > 0 {
        format!("{}h ago", duration.num_hours())
    } else if duration.num_minutes() > 0 {
        format!("{}m ago", duration.num_minutes())
    } else {
        "just now".to_string()
    }
}

pub fn format_task(task: &Task, show_id: bool) -> String {
    let mut parts = Vec::new();
    
    if show_id {
        parts.push(format!("[{}]", &task.id[..8]));
    }
    
    // Status
    let status = if task.is_completed {
        "✓".green()
    } else if task.is_overdue() {
        "⚠".red()
    } else {
        "○".yellow()
    };
    parts.push(status.to_string());
    
    // Priorität
    let priority_color = match task.priority {
        Priority::Low => "green",
        Priority::Medium => "yellow", 
        Priority::High => "red",
        Priority::Critical => "magenta",
    };
    let priority_text = format!("[{}]", task.priority.to_string()).color(priority_color);
    parts.push(priority_text.to_string());
    
    // Titel
    let title = if task.is_completed {
        task.title.strikethrough()
    } else {
        task.title.normal()
    };
    parts.push(title.to_string());
    
    // Tags
    if !task.tags.is_empty() {
        let tags = task.tags.iter().map(|t| format!("#{}", t)).collect::<Vec<_>>().join(" ");
        parts.push(format!("({})", tags).blue().to_string());
    }
    
    // Deadline
    if let Some(deadline) = task.deadline {
        let deadline_str = if task.is_overdue() {
            format!("OVERDUE: {}", format_deadline(&deadline)).red()
        } else {
            format!("Due: {}", format_deadline(&deadline)).cyan()
        };
        parts.push(deadline_str.to_string());
    }
    
    parts.join(" ")
}

pub fn filter_tasks<'a>(tasks: &'a [&'a Task], filter: &TaskFilter) -> Vec<&'a Task> {
    tasks.iter().filter(|task| {
        match filter {
            TaskFilter::All => true,
            TaskFilter::Pending => !task.is_completed,
            TaskFilter::Completed => task.is_completed,
            TaskFilter::Overdue => task.is_overdue(),
            TaskFilter::ByPriority(priority) => &task.priority == priority,
            TaskFilter::ByTag(tag) => task.tags.contains(tag),
            TaskFilter::ByDeadline(deadline) => {
                task.deadline.as_ref().map(|d| d.date_naive() == deadline.date_naive()).unwrap_or(false)
            }
        }
    }).cloned().collect()
}

pub fn sort_tasks(tasks: &mut [&Task], sort: &TaskSort) {
    tasks.sort_by(|a, b| {
        match sort {
            TaskSort::CreatedAt => b.created_at.cmp(&a.created_at),
            TaskSort::UpdatedAt => b.updated_at.cmp(&a.updated_at),
            TaskSort::Priority => b.priority.cmp(&a.priority),
            TaskSort::Deadline => {
                match (a.deadline, b.deadline) {
                    (Some(a_deadline), Some(b_deadline)) => a_deadline.cmp(&b_deadline),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                }
            }
            TaskSort::Title => a.title.cmp(&b.title),
            TaskSort::Completion => a.is_completed.cmp(&b.is_completed),
        }
    });
}

pub fn parse_tags(tags_str: &str) -> Vec<String> {
    tags_str
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
} 