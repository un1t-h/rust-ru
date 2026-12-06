use std::path::PathBuf;
use todo::{Priority, TaskError};

fn main() {
    if let Err(e) = run() {
        eprintln!("ошибка: {e}");
        std::process::exit(1);
    }
}

fn parse_id(s: Option<&String>) -> Result<u32, TaskError> {
    s.and_then(|s| s.parse().ok())
        .ok_or_else(|| TaskError::Usage("ожидался числовой id".into()))
}

fn run() -> Result<(), TaskError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = PathBuf::from(std::env::var("TODO_FILE").unwrap_or_else(|_| "tasks.json".into()));
    let mut tasks = todo::load(&path)?;

    match args.first().map(|s| s.as_str()) {
        Some("add") => {
            let title = args.get(1).cloned().unwrap_or_default();
            let priority = args
                .get(2)
                .and_then(|s| Priority::parse(s))
                .unwrap_or(Priority::Medium);
            let id = todo::add(&mut tasks, &title, priority)?;
            todo::save(&path, &tasks)?;
            println!("добавлена задача #{id}");
        }
        Some("list") => {
            let pending = todo::pending(&tasks);
            if pending.is_empty() {
                println!("нет активных задач");
            }
            for t in pending {
                println!("#{} [{}] {}", t.id, t.priority.label(), t.title);
            }
        }
        Some("done") => {
            let id = parse_id(args.get(1))?;
            todo::complete(&mut tasks, id)?;
            todo::save(&path, &tasks)?;
            println!("задача #{id} выполнена");
        }
        Some("remove") => {
            let id = parse_id(args.get(1))?;
            todo::remove(&mut tasks, id)?;
            todo::save(&path, &tasks)?;
            println!("задача #{id} удалена");
        }
        _ => {
            println!("использование: todo <add|list|done|remove> [аргументы]");
            println!("  add <название> [low|medium|high]");
            println!("  list");
            println!("  done <id>");
            println!("  remove <id>");
        }
    }
    Ok(())
}
