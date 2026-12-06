use serde::{Deserialize, Serialize};
use std::fmt;

/// Приоритет задачи. Порядок вариантов задаёт Ord: Low < Medium < High.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    /// Разбирает строку в приоритет. Принимает полные и короткие формы.
    pub fn parse(s: &str) -> Option<Priority> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Some(Priority::Low),
            "medium" | "med" | "m" => Some(Priority::Medium),
            "high" | "h" => Some(Priority::High),
            _ => None,
        }
    }

    /// Человекочитаемая метка.
    pub fn label(self) -> &'static str {
        match self {
            Priority::Low => "низкий",
            Priority::Medium => "средний",
            Priority::High => "высокий",
        }
    }
}

/// Одна задача.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}

impl Task {
    pub fn new(id: u32, title: String, priority: Priority) -> Self {
        Self {
            id,
            title,
            priority,
            done: false,
        }
    }
}

/// Ошибки домена.
#[derive(Debug)]
pub enum TaskError {
    Io(std::io::Error),
    Json(serde_json::Error),
    NotFound(u32),
    EmptyTitle,
    Usage(String),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            TaskError::Json(e) => write!(f, "ошибка JSON: {e}"),
            TaskError::NotFound(id) => write!(f, "задача {id} не найдена"),
            TaskError::EmptyTitle => write!(f, "название не может быть пустым"),
            TaskError::Usage(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for TaskError {}

impl From<std::io::Error> for TaskError {
    fn from(e: std::io::Error) -> Self {
        TaskError::Io(e)
    }
}
impl From<serde_json::Error> for TaskError {
    fn from(e: serde_json::Error) -> Self {
        TaskError::Json(e)
    }
}
