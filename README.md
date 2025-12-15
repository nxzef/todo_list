# 📝 Rust CLI To-Do List

A simple **command-line To-Do application** written in **Rust**.  
This project was built to practice core Rust concepts such as ownership, enums, file I/O, error handling, and project organization.

The app allows users to manage tasks directly from the terminal and persists data locally using a JSON file.

---

## ✨ Features

- Add new tasks
- View all tasks
- Mark tasks as completed
- Delete tasks
- Persistent storage using a local JSON file
- Simple keyboard-driven CLI interface

---

## 🧠 Concepts Practiced

This project focuses on learning and applying:

- Rust ownership & borrowing
- Structs and enums
- Pattern matching
- Collections (`Vec`)
- File I/O
- Error handling
- Module separation
- Serialization & deserialization using `serde`

---

## 📂 Project Structure

```
todo/
├── Cargo.toml
├── tasks.json
└── src/
    ├── main.rs      # Application entry point & CLI loop
    └── task.rs      # Task data model and enums
```

---

## ▶️ How to Run

Make sure you have Rust installed:

```bash
rustc --version
```

Clone the repository and run:

```bash
cargo run
```

The app will automatically load tasks from `tasks.json` if it exists.

---

## 💾 Data Storage

All tasks are stored locally in a `tasks.json` file.

Example format:

```json
[
  {
    "id": 1,
    "text": "Learn Rust ownership",
    "status": "PENDING"
  },
  {
    "id": 2,
    "text": "Finish CLI To-Do app",
    "status": "COMPLETED"
  }
]
```

---

## 🎯 Purpose of This Project

This project is intentionally kept simple.  
The goal is **learning Rust fundamentals through hands-on practice**, not building a production-ready task manager.

Future improvements may include:
- Editing tasks
- Filtering completed/pending tasks
- Colored terminal output
- Improved error handling
- Refactoring into additional modules

---

## 📜 License

This project is open-source and free to use for learning purposes.
