pub struct Task {
    pub description: String,
    pub done: bool,
}

pub fn add_task(tasks: &mut Vec<Task>, desc: String) {
    let task = Task { description: desc, done: true };
    tasks.push(task);
    println!("New task has been added!");
}

pub fn list_tasks(tasks: &Vec<Task>) {
    if tasks.is_empty() {
        println!("Empty task yet");
        return;
    }

    println!("===Tasks List===");
    for (i, task) in tasks.iter().enumerate() {
        let status = if task.done { "|x|" } else { "| |" };
        println!("{}. {} {}", i+1, status, task.description);
    }
}

pub fn mark_done(tasks: &mut Vec<Task>, id: usize) {
    if id == 0 || id > tasks.len() {
        println!("Error: task number {} is invalid!", id);
        return;
    }

    let index = id - 1;
    tasks[index].done = true;
    println!("Task {} has been done!", id);
}

pub fn remove_task(tasks: &mut Vec<Task>, id: usize) {
    if id == 0 || id > tasks.len() {
        println!("Error: task number {} is invalid!", id);
        return;
    }

    let index = id - 1;
    tasks.remove(index);
    println!("Task {} has been removed", id);
}
