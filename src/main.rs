mod task;

use std::{ fs, io::{self, Write} };

use task::{Status, Task};

const FILE_PATH: &str = "tasks.json";

fn main() {
    let mut tasks = load_tasks();

    loop {
        print_tasks(&tasks);
        print_menu();

        let choice = read_input();

        match choice.as_str() {
            "a" => add_task(&mut tasks),
            "m" => mark_task_done(&mut tasks),
            "d" => delete_task(&mut tasks),
            "q" => {
                save_tasks(&tasks);
                println!("Tasks saved. Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }
}

fn load_tasks() -> Vec<Task> {
    if let Ok(data) = fs::read_to_string(FILE_PATH) {
        serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
    } else {
        Vec::new()
    }
}

fn save_tasks(tasks: &Vec<Task>) {
    let json = serde_json::to_string_pretty(tasks).expect("Failed to serialize tasks");
    fs::write(FILE_PATH, json).expect("Failed to write file");
}

fn print_tasks(tasks: &Vec<Task>) {
    println!("\n===== TO-DO LIST =====");

    if tasks.is_empty() {
        println!("No tasks available.");
        return;
    }

    for task in tasks {
        let status = match task.status {
            Status::PENDING => "[ ]",
            Status::COMPLETED => "[x]",
        };

        println!("{} {}: {}", status, task.id, task.text);
    }
}

fn print_menu() {
    println!("\nOptions:");
    println!("(a) Add task");
    println!("(m) Mark task as done");
    println!("(d) Delete task");
    println!("(q) Quit");
    print!("Enter choice: ");
    io::stdout().flush().unwrap();
}

fn read_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_lowercase()
}

fn add_task(tasks: &mut Vec<Task>) {
    print!("Enter task description: ");
    io::stdout().flush().unwrap();

    let text = read_input();
    let next_id = tasks.last().map(|t| t.id + 1).unwrap_or(1);

    tasks.push(Task {
        id: next_id,
        text,
        status: Status::PENDING,
    });
}

fn mark_task_done(tasks: &mut Vec<Task>) {
    print!("Enter task id to mark as done: ");
    io::stdout().flush().unwrap();

    let id: u32 = match read_input().parse() {
        Ok(n) => n,
        Err(_) => return,
    };

    for task in tasks {
        if task.id == id {
            task.status = Status::COMPLETED;
            break;
        }
    }
}

fn delete_task(tasks: &mut Vec<Task>) {
    print!("Enter task id to delete: ");
    io::stdout().flush().unwrap();

    let id: u32 = match read_input().parse() {
        Ok(n) => n,
        Err(_) => return,
    };

    tasks.retain(|task| task.id != id);
}
