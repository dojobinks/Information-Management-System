use std::io::{self, Write};

struct Student {
    name: String,
    id: String,
    course: String,
}

fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn prompt(label: &str) -> String {
    print!("{}", label);
    io::stdout().flush().unwrap();
    read_line()
}

fn add_student(students: &mut Vec<Student>) {
    println!("\n--- Add Student ---");

    let name = prompt("Enter Name: ");
    let id = prompt("Enter Student ID: ");
    let course = prompt("Enter Course: ");

    if name.is_empty() || id.is_empty() || course.is_empty() {
        println!("All fields are required. Student not added.");
        return;
    }

    students.push(Student { name, id, course });
    println!("Student added successfully!");
}

fn display_students(students: &[Student]) {
    println!("\n--- Student Records ---");

    if students.is_empty() {
        println!("No student records found.");
        return;
    }

    for (i, s) in students.iter().enumerate() {
        println!(
            "{}. Name: {} | ID: {} | Course: {}",
            i + 1,
            s.name,
            s.id,
            s.course
        );
    }
}

fn search_student(students: &[Student]) {
    println!("\n--- Search Student ---");

    let id = prompt("Enter Student ID to search: ");
    let mut found = false;

    for s in students {
        if s.id == id {
            println!("Student found:");
            println!("Name: {}", s.name);
            println!("ID: {}", s.id);
            println!("Course: {}", s.course);
            found = true;
            break;
        }
    }

    if !found {
        println!("No student found with ID: {}", id);
    }
}

fn main() {
    let mut students: Vec<Student> = Vec::new();
    let mut running = true;

    while running {
        println!("\n=== Student Information Management System ===");
        println!("1. Add Student");
        println!("2. Display All Students");
        println!("3. Search Student by ID");
        println!("4. Exit");

        let choice = prompt("Enter your choice: ");

        if choice == "1" {
            add_student(&mut students);
        } else if choice == "2" {
            display_students(&students);
        } else if choice == "3" {
            search_student(&students);
        } else if choice == "4" {
            println!("Exiting program. Goodbye!");
            running = false;
        } else {
            println!("Invalid choice. Please enter 1-4.");
        }
    }
}