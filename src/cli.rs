use clap::{Parser, Subcommand, ValueEnum};
use crate::models::{TaskFilter, TaskSort};

#[derive(Parser)]
#[command(name = "taskmaster")]
#[command(about = "Ein mächtiges Terminal-basiertes Task-Management-System")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Startet die interaktive Terminal-UI
    Interactive,
    
    /// Fügt eine neue Aufgabe hinzu
    Add {
        /// Titel der Aufgabe
        title: String,
        
        /// Beschreibung der Aufgabe
        #[arg(long)]
        description: Option<String>,
        
        /// Priorität (low, medium, high, critical)
        #[arg(short, long, default_value = "medium")]
        priority: String,
        
        /// Tags (kommagetrennt)
        #[arg(short, long)]
        tags: Option<String>,
        
        /// Deadline (YYYY-MM-DD oder YYYY-MM-DD HH:MM)
        #[arg(long)]
        deadline: Option<String>,
    },
    
    /// Listet Aufgaben auf
    List {
        /// Filter für Aufgaben
        #[arg(short, long, value_enum, default_value = "all")]
        filter: FilterOption,
        
        /// Sortierung
        #[arg(short, long, value_enum, default_value = "priority")]
        sort: SortOption,
    },
    
    /// Markiert eine Aufgabe als erledigt
    Complete {
        /// ID der Aufgabe
        id: String,
    },
    
    /// Löscht eine Aufgabe
    Delete {
        /// ID der Aufgabe
        id: String,
    },
    
    /// Zeigt Statistiken an
    Stats,
}

#[derive(ValueEnum, Clone)]
pub enum FilterOption {
    All,
    Pending,
    Completed,
    Overdue,
}

#[derive(ValueEnum, Clone)]
pub enum SortOption {
    CreatedAt,
    UpdatedAt,
    Priority,
    Deadline,
    Title,
    Completion,
}

impl From<FilterOption> for TaskFilter {
    fn from(filter: FilterOption) -> Self {
        match filter {
            FilterOption::All => TaskFilter::All,
            FilterOption::Pending => TaskFilter::Pending,
            FilterOption::Completed => TaskFilter::Completed,
            FilterOption::Overdue => TaskFilter::Overdue,
        }
    }
}

impl From<SortOption> for TaskSort {
    fn from(sort: SortOption) -> Self {
        match sort {
            SortOption::CreatedAt => TaskSort::CreatedAt,
            SortOption::UpdatedAt => TaskSort::UpdatedAt,
            SortOption::Priority => TaskSort::Priority,
            SortOption::Deadline => TaskSort::Deadline,
            SortOption::Title => TaskSort::Title,
            SortOption::Completion => TaskSort::Completion,
        }
    }
} 