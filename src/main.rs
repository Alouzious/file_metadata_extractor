use std::io;
use std::collections::HashMap; // For storing file info
use std::fs;                    // To check files
use std::path::Path;            // To handle file paths
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{DateTime, Local};  // For human-readable datetime

#[derive(Debug)]
struct FileMetadata {
    size: u64,
    created: String,
    file_type: String,
}

fn main() {
    // Create a HashMap to store all files' metadata
    let mut files_map: HashMap<String, FileMetadata> = HashMap::new();

    loop {
        println!("Enter the file path you want to store (or type 'exit' to finish):");

        let mut file_path = String::new();
        io::stdin()
            .read_line(&mut file_path)
            .expect("Failed to read line");

        let file_path = file_path.trim();

        // Exit condition
        if file_path.eq_ignore_ascii_case("exit") {
            break;
        }

        let path = Path::new(file_path);

        if !path.exists() {
            println!("File does not exist. Try again.");
            continue;
        }

        // Get metadata
        let metadata = fs::metadata(path).expect("Unable to read metadata");

        // File size
        let file_size = metadata.len();

        // Created time (human-readable)
        let created = metadata.created().unwrap_or(SystemTime::now());
        let datetime: DateTime<Local> = created.into();
        let created_time = datetime.format("%Y-%m-%d %H:%M:%S").to_string();

        // File type
        let file_type = if path.is_file() {
            "File"
        } else if path.is_dir() {
            "Directory"
        } else {
            "Other"
        };

        // Create FileMetadata struct
        let file_info = FileMetadata {
            size: file_size,
            created: created_time,
            file_type: file_type.to_string(),
        };

        // Store in HashMap
        files_map.insert(file_path.to_string(), file_info);

        println!("✅ File metadata added!\n");
    }

    // Print all files collected
    println!("\n📂 All collected file metadata:");
    for (filename, info) in &files_map {
        println!("{} -> {:?}", filename, info);
    }
}
