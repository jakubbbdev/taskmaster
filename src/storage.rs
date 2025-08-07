use crate::error::TaskMasterError;
use crate::models::Task;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub struct TaskStorage {
    file_path: PathBuf,
    tasks: HashMap<String, Task>,
}

impl TaskStorage {
    pub fn new() -> Result<Self, TaskMasterError> {
        let file_path = Self::get_storage_path()?;
        let tasks = if file_path.exists() {
            Self::load_from_file(&file_path)?
        } else {
            HashMap::new()
        };
        
        Ok(Self { file_path, tasks })
    }
    
    fn get_storage_path() -> Result<PathBuf, TaskMasterError> {
        let mut path = dirs::config_dir()
            .ok_or_else(|| TaskMasterError::Config("Could not find config directory".to_string()))?;
        path.push("taskmaster");
        fs::create_dir_all(&path)?;
        path.push("tasks.json");
        Ok(path)
    }
    
    fn load_from_file(path: &PathBuf) -> Result<HashMap<String, Task>, TaskMasterError> {
        let content = fs::read_to_string(path)?;
        let tasks: Vec<Task> = serde_json::from_str(&content)?;
        Ok(tasks.into_iter().map(|task| (task.id.clone(), task)).collect())
    }
    
    pub fn save(&self) -> Result<(), TaskMasterError> {
        let tasks: Vec<&Task> = self.tasks.values().collect();
        let content = serde_json::to_string_pretty(&tasks)?;
        fs::write(&self.file_path, content)?;
        Ok(())
    }
    
    pub fn add_task(&mut self, task: Task) -> Result<(), TaskMasterError> {
        self.tasks.insert(task.id.clone(), task);
        self.save()?;
        Ok(())
    }
    
    pub fn get_task(&self, id: &str) -> Option<&Task> {
        self.tasks.get(id)
    }
    
    pub fn get_task_mut(&mut self, id: &str) -> Option<&mut Task> {
        self.tasks.get_mut(id)
    }
    
    pub fn get_all_tasks(&self) -> Vec<&Task> {
        self.tasks.values().collect()
    }
    
    pub fn update_task(&mut self, task: Task) -> Result<(), TaskMasterError> {
        self.tasks.insert(task.id.clone(), task);
        self.save()?;
        Ok(())
    }
    
    pub fn delete_task(&mut self, id: &str) -> Result<bool, TaskMasterError> {
        let removed = self.tasks.remove(id).is_some();
        if removed {
            self.save()?;
        }
        Ok(removed)
    }
    
    pub fn filter_tasks<F>(&self, filter: F) -> Vec<&Task>
    where
        F: Fn(&&Task) -> bool,
    {
        self.tasks.values().filter(filter).collect()
    }
} 