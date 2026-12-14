use std::io::{self, Write};

struct Student {
    name: String,
    id: String,
    course: String,
}

// Shows a prompt and reads one trimmed line
fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush");
    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input).expect("Failed to read");
    if bytes == 0 {
        std::process::exit(0); // input was closed
    }
    input.trim().to_string()
}

// Repeats the prompt until the user types something
fn read_required(prompt: &str) -> String {
    loop {
        let value = read_input(prompt);
        if !value.is_empty() {
            return value;
        }
        println!("This field cannot be empty.");
    }
}

fn find_student<'a>(students: &'a [Student], id: &str) -> Option<&'a Student> {
    students.iter().find(|s| s.id == id)
}

fn print_student(s: &Student) {
    println!("ID: {} | Name: {} | Course: {}", s.id, s.name, s.course);
}

fn add_student(students: &mut Vec<Student>) {
    let id = read_required("Student ID: ");
    if find_student(students, &id).is_some() {
        println!("That Student ID already exists.");
        return;
    }
    let name = read_required("Name: ");
    let course = read_required("Course: ");
    students.push(Student { name, id, course });
    println!("Student added.");
}

fn display_students(students: &[Student]) {
    if students.is_empty() {
        println!("No student records yet.");
        return;
    }
    for student in students {
        print_student(student);
    }
}

fn search_student(students: &[Student]) {
    let id = read_required("Enter Student ID: ");
    match find_student(students, &id) {
        Some(student) => print_student(student),
        None => println!("Student not found."),
    }
}

fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n=== Student Information Management System ===");
        println!("1. Add student\n2. Display all\n3. Search by ID\n4. Exit");

        match read_input("Choice: ").as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Enter 1 to 4."),
        }
    }
}
