use crate::error::TaskMasterError;
use crate::models::{Priority, Task, TaskFilter, TaskSort, TaskStats};
use crate::storage::TaskStorage;
use crate::utils::{format_task, parse_deadline, parse_tags};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};

pub struct TaskMasterApp {
    storage: TaskStorage,
}

impl TaskMasterApp {
    pub fn new() -> Result<Self, TaskMasterError> {
        let storage = TaskStorage::new()?;
        Ok(Self { storage })
    }
    
    pub async fn run_interactive(&mut self) -> Result<(), TaskMasterError> {
        println!("{}", "TaskMaster - Terminal Task Manager".cyan().bold());
        println!("Interaktive UI wird implementiert...");
        
        // Hier würde die TUI-Integration erfolgen
        // Für jetzt zeigen wir die Aufgaben an
        self.list_tasks(TaskFilter::All, TaskSort::Priority).await?;
        
        Ok(())
    }
    
    pub async fn add_task(
        &mut self,
        title: String,
        description: Option<String>,
        priority: String,
        tags: Option<String>,
        deadline: Option<String>,
    ) -> Result<(), TaskMasterError> {
        let priority = Priority::from_str(&priority)
            .map_err(|e| TaskMasterError::InvalidPriority { priority: e })?;
        
        let tags = tags.map(|t| parse_tags(&t)).unwrap_or_default();
        
        let deadline = if let Some(deadline_str) = deadline {
            Some(parse_deadline(&deadline_str)
                .map_err(|e| TaskMasterError::InvalidDate { date: e })?)
        } else {
            None
        };
        
        let task = Task::new(title.clone(), description, priority, tags, deadline);
        
        self.storage.add_task(task)?;
        
        println!("{}", "✓ Aufgabe erfolgreich hinzugefügt!".green().bold());
        println!("Titel: {}", title);
        
        Ok(())
    }
    
    pub async fn list_tasks(&self, filter: TaskFilter, sort: TaskSort) -> Result<(), TaskMasterError> {
        let mut tasks = self.storage.get_all_tasks();
        
        // Filter anwenden
        tasks = self.apply_filter(tasks, &filter);
        
        // Sortieren
        self.apply_sort(&mut tasks, &sort);
        
        if tasks.is_empty() {
            println!("{}", "Keine Aufgaben gefunden.".yellow());
            return Ok(());
        }
        
        println!("{}", format!("Aufgaben ({} gefunden):", tasks.len()).cyan().bold());
        println!("{}", "─".repeat(80));
        
        for task in tasks {
            println!("{}", format_task(task, true));
        }
        
        Ok(())
    }
    
    pub async fn complete_task(&mut self, id: String) -> Result<(), TaskMasterError> {
        let task_title = {
            if let Some(task) = self.storage.get_task(&id) {
                task.title.clone()
            } else {
                return Err(TaskMasterError::TaskNotFound { id: id.clone() });
            }
        };
        
        if let Some(task) = self.storage.get_task(&id) {
            let mut updated_task = task.clone();
            updated_task.complete();
            self.storage.update_task(updated_task)?;
            println!("{}", format!("✓ Aufgabe '{}' als erledigt markiert!", task_title).green().bold());
        }
        
        Ok(())
    }
    
    pub async fn delete_task(&mut self, id: String) -> Result<(), TaskMasterError> {
        let task_title = {
            if let Some(task) = self.storage.get_task(&id) {
                task.title.clone()
            } else {
                return Err(TaskMasterError::TaskNotFound { id: id.clone() });
            }
        };
        
        if self.storage.delete_task(&id)? {
            println!("{}", format!("🗑️  Aufgabe '{}' gelöscht!", task_title).red().bold());
        }
        
        Ok(())
    }
    
    pub async fn show_stats(&self) -> Result<(), TaskMasterError> {
        let tasks = self.storage.get_all_tasks();
        let tasks_vec: Vec<Task> = tasks.iter().map(|t| (*t).clone()).collect();
        let stats = TaskStats::from_tasks(&tasks_vec);
        
        println!("{}", "📊 TaskMaster Statistiken".cyan().bold());
        println!("{}", "─".repeat(50));
        
        // Allgemeine Statistiken
        println!("📋 Gesamtaufgaben: {}", stats.total_tasks);
        println!("✅ Erledigt: {} ({:.1}%)", 
            stats.completed_tasks, 
            stats.completion_rate
        );
        println!("⏳ Ausstehend: {}", stats.pending_tasks);
        println!("⚠️  Überfällig: {}", stats.overdue_tasks);
        
        // Fortschrittsbalken
        if stats.total_tasks > 0 {
            let progress = (stats.completion_rate / 100.0) as f32;
            let bar = ProgressBar::new(100);
            bar.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos:>7}/{len:7} {msg}")
                    .unwrap()
                    .progress_chars("#>-")
            );
            bar.set_position((progress * 100.0) as u64);
            bar.finish_with_message(format!("{:.1}% erledigt", stats.completion_rate));
        }
        
        // Statistiken nach Priorität
        println!("\n{}", "🎯 Nach Priorität:".yellow().bold());
        for (priority, count) in &stats.tasks_by_priority {
            let color = match priority {
                Priority::Low => "green",
                Priority::Medium => "yellow",
                Priority::High => "red",
                Priority::Critical => "magenta",
            };
            println!("  {}: {}", 
                priority.to_string().color(color), 
                count
            );
        }
        
        // Top Tags
        if !stats.tasks_by_tag.is_empty() {
            println!("\n{}", "🏷️  Top Tags:".blue().bold());
            let mut sorted_tags: Vec<_> = stats.tasks_by_tag.iter().collect();
            sorted_tags.sort_by(|a, b| b.1.cmp(a.1));
            
            for (tag, count) in sorted_tags.iter().take(5) {
                println!("  #{}: {}", tag, count);
            }
        }
        
        Ok(())
    }
    
    fn apply_filter<'a>(&self, tasks: Vec<&'a Task>, filter: &TaskFilter) -> Vec<&'a Task> {
        tasks.into_iter().filter(|task| {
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
        }).collect()
    }
    
    fn apply_sort(&self, tasks: &mut Vec<&Task>, sort: &TaskSort) {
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
} 