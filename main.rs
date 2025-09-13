use std::io;
use std::fs::OpenOptions;
use std::io::BufReader;
use std::env;
use chrono::Local;
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize)]
struct Habit {
    date: String,
    habit: String,
    note: String,
}

#[derive(Serialize, Deserialize)]
struct HabitRecord {
    date: String,
    completed_habits: Vec<String>,
}

// ✅ Load records from JSON file
fn load_records() -> Vec<HabitRecord> {
    match OpenOptions::new()
        .read(true)
        .create(true)
        .open("records.json")
    {
        Ok(file) => {
            let reader = BufReader::new(file);
            match serde_json::from_reader(reader) {
                Ok(records) => records,
                Err(_) => vec![], // return empty if file empty or invalid
            }
        }
        Err(_) => vec![], // no file yet → start fresh
    }
}

// ✅ Save records back to JSON
fn save_records(records: &Vec<HabitRecord>) {
    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("records.json")
    {
        Ok(file) => {
            if let Err(e) = serde_json::to_writer_pretty(file, records) {
                println!("⚠️ Failed to save records: {}", e);
            }
        }
        Err(e) => println!("⚠️ Cannot open records.json: {}", e),
    }
}

// ✅ Load habits list
fn load_habits() -> Vec<Habit> {
    match OpenOptions::new()
        .read(true)
        .create(true)
        .open("habits.json")
    {
        Ok(file) => {
            let reader = BufReader::new(file);
            match serde_json::from_reader(reader) {
                Ok(entries) => {
                    let habits_vec: Vec<Habit> = entries;
                    println!("📁 Loaded {} existing habits", habits_vec.len());
                    habits_vec
                }
                Err(_) => {
                    println!("📁 No valid habit data found. Starting fresh.");
                    vec![]
                }
            }
        }
        Err(e) => {
            println!("📁 Could not open habits file ({}). Starting fresh.", e);
            vec![]
        }
    }
}

// ✅ Save habits back to JSON
fn save_habits(habits: &Vec<Habit>) {
    let current_dir = env::current_dir().unwrap_or_else(|_| ".".into());
    println!("💾 Saving to: {:?}/habits.json", current_dir);

    match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open("habits.json")
    {
        Ok(file) => {
            if let Err(e) = serde_json::to_writer_pretty(file, habits) {
                println!("⚠️ Failed to save habit: {}", e);
            }
        }
        Err(e) => println!("⚠️ Cannot create/open habits file: {}", e),
    }
}

// ✅ Add a new habit
fn add_habit(habits: &mut Vec<Habit>) {
    println!("What is your habit?");
    let habit = get_user_input().trim().to_string();
    if habit.is_empty() {
        println!("❌ Habit cannot be empty!");
        return;
    }

    println!("Enter a note (or press Enter to skip):");
    let note = get_user_input().trim().to_string();

    habits.push(Habit {
        date: Local::now().format("%d-%m-%Y").to_string(),
        habit,
        note,
    });

    save_habits(habits);
    println!("✅ Habit added successfully!");
}

// ✅ Show all habits
fn view_habits(habits: &Vec<Habit>) {
    if habits.is_empty() {
        println!("📁 No habits found.");
        return;
    }

    println!("📜 Your Habits:");
    for h in habits {
        println!("Habit: {} | Note: {}", h.habit, h.note);
    }
}

// ✅ Mark habit done for today
fn mark_habit_done(records: &mut Vec<HabitRecord>) {
    let today = Local::now().format("%d-%m-%Y").to_string();
    println!("What habit do you want to mark done?");
    let habit_name = get_user_input().trim().to_string();

    if let Some(record) = records.iter_mut().find(|r| r.date == today) {
        if record.completed_habits.contains(&habit_name) {
            println!("⚠️ Habit already marked done today!");
            return;
        }
        record.completed_habits.push(habit_name);
    } else {
        records.push(HabitRecord {
            date: today,
            completed_habits: vec![habit_name],
        });
    }

    save_records(records);
    println!("✅ Habit marked done!");
}

// ✅ Simple input function
fn get_user_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input
}

// ✅ Main loop
fn main() {
    let mut habits = load_habits();
    let mut records = load_records();

    loop {
        println!(" === Habit Tracker === ");
        println!("1. Add Habit");
        println!("2. Mark Habit as Done");
        println!("3. View Habits");
        println!("4. Quit");

        let choice = get_user_input();
        match choice.trim() {
            "1" => add_habit(&mut habits),
            "2" => mark_habit_done(&mut records),
            "3" => view_habits(&habits),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option, try again."),
        }
    }
}
