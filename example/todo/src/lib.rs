//! Ядро CLI-менеджера задач: типы, ошибки и операции над списком.

pub mod store;
pub mod task;

pub use store::{load, next_id, save};
pub use task::{Priority, Task, TaskError};

/// Добавляет задачу, возвращает её id.
///
/// ```
/// use todo::{add, Priority};
/// let mut tasks = Vec::new();
/// let id = add(&mut tasks, "купить хлеб", Priority::High).unwrap();
/// assert_eq!(id, 1);
/// assert_eq!(tasks.len(), 1);
/// ```
pub fn add(tasks: &mut Vec<Task>, title: &str, priority: Priority) -> Result<u32, TaskError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TaskError::EmptyTitle);
    }
    let id = next_id(tasks);
    tasks.push(Task::new(id, title.to_string(), priority));
    Ok(id)
}

/// Отмечает задачу выполненной.
pub fn complete(tasks: &mut [Task], id: u32) -> Result<(), TaskError> {
    let t = tasks
        .iter_mut()
        .find(|t| t.id == id)
        .ok_or(TaskError::NotFound(id))?;
    t.done = true;
    Ok(())
}

/// Удаляет задачу по id.
pub fn remove(tasks: &mut Vec<Task>, id: u32) -> Result<(), TaskError> {
    let pos = tasks
        .iter()
        .position(|t| t.id == id)
        .ok_or(TaskError::NotFound(id))?;
    tasks.remove(pos);
    Ok(())
}

/// Невыполненные задачи, отсортированные по приоритету (высокий первым), затем по id.
pub fn pending(tasks: &[Task]) -> Vec<&Task> {
    let mut v: Vec<&Task> = tasks.iter().filter(|t| !t.done).collect();
    v.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Task> {
        let mut v = Vec::new();
        add(&mut v, "низкая", Priority::Low).unwrap();
        add(&mut v, "высокая", Priority::High).unwrap();
        add(&mut v, "средняя", Priority::Medium).unwrap();
        v
    }

    #[test]
    fn add_assigns_sequential_ids() {
        let v = sample();
        assert_eq!(v.iter().map(|t| t.id).collect::<Vec<_>>(), vec![1, 2, 3]);
    }

    #[test]
    fn add_rejects_empty_title() {
        let mut v = Vec::new();
        assert!(matches!(
            add(&mut v, "   ", Priority::Low),
            Err(TaskError::EmptyTitle)
        ));
    }

    #[test]
    fn complete_marks_done() {
        let mut v = sample();
        complete(&mut v, 2).unwrap();
        assert!(v[1].done);
    }

    #[test]
    fn complete_unknown_id_errors() {
        let mut v = sample();
        assert!(matches!(complete(&mut v, 99), Err(TaskError::NotFound(99))));
    }

    #[test]
    fn remove_deletes() {
        let mut v = sample();
        remove(&mut v, 2).unwrap();
        assert_eq!(v.len(), 2);
        assert!(v.iter().all(|t| t.id != 2));
    }

    #[test]
    fn pending_sorts_by_priority() {
        let mut v = sample();
        complete(&mut v, 2).unwrap(); // убрали высокую
        let p = pending(&v);
        assert_eq!(
            p.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
            vec!["средняя", "низкая"]
        );
    }

    #[test]
    fn priority_parse_forms() {
        assert_eq!(Priority::parse("h"), Some(Priority::High));
        assert_eq!(Priority::parse("MEDIUM"), Some(Priority::Medium));
        assert_eq!(Priority::parse("nope"), None);
    }
}
