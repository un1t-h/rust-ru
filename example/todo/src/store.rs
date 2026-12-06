use crate::task::{Task, TaskError};
use std::fs;
use std::path::Path;

/// Загружает задачи из JSON-файла. Нет файла — пустой список.
pub fn load(path: &Path) -> Result<Vec<Task>, TaskError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    Ok(serde_json::from_str(&text)?)
}

/// Сохраняет задачи в JSON (pretty).
pub fn save(path: &Path, tasks: &[Task]) -> Result<(), TaskError> {
    let text = serde_json::to_string_pretty(tasks)?;
    fs::write(path, text)?;
    Ok(())
}

/// Следующий свободный id.
pub fn next_id(tasks: &[Task]) -> u32 {
    tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1
}
