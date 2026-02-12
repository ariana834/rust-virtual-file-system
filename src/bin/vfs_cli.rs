use colored::Colorize;
use my_vfs::storage::Storage;
use my_vfs::vfs::Vfs;
use std::io::{self, Read, Seek, Write};

fn main() {
    let mut vfs = match Storage::open("test.vfs") {
        Ok(storage) => Vfs::new(storage),
        Err(e) => {
            eprintln!("{}", format!("failed to open filesystem: {}", e).red());
            return;
        }
    };
    let stdin = io::stdin();
    loop {
        let prompt = match vfs.cwd_path() {
            Ok(p) => format!("vfs{}> ", p),
            Err(_) => "vfs?> ".to_string(),
        };
        print!("{}", prompt.bright_magenta().bold());
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if stdin.read_line(&mut line).is_err() {
            println!("{}", "stdin error".red());
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "mkdir" if parts.len() == 2 => {
                if let Err(e) = vfs.create_dir(parts[1]) {
                    println!("{}", format!("error: {}", e).red());
                }
            }

            "touch" if parts.len() == 2 => {
                if let Err(e) = vfs.create(parts[1]) {
                    println!("{}", format!("error: {}", e).red());
                }
            }

            "ls" if parts.len() == 2 => match vfs.read_dir(parts[1]) {
                Ok(entries) => {
                    for (name, _) in entries {
                        println!("{}", name.bright_magenta());
                    }
                }
                Err(e) => println!("{}", format!("error: {}", e).red()),
            },

            "cat" if parts.len() == 2 => match vfs.open(parts[1]) {
                Ok(mut file) => {
                    let mut buf = String::new();
                    if let Err(e) = file.read_to_string(&mut buf) {
                        println!("{}", format!("error: {}", e).red());
                    } else {
                        println!("{}", buf);
                    }
                }
                Err(e) => println!("{}", format!("error: {}", e).red()),
            },

            "write" if parts.len() >= 3 => match vfs.open(parts[1]) {
                Ok(mut file) => {
                    let text = parts[2..].join(" ");
                    if let Err(e) = file.seek(std::io::SeekFrom::End(0)) {
                        println!("{}", format!("error: {}", e).red());
                        continue;
                    }
                    if let Err(e) = file.write_all(text.as_bytes()) {
                        println!("{}", format!("error: {}", e).red());
                    }
                }
                Err(e) => println!("{}", format!("error: {}", e).red()),
            },

            "rm" if parts.len() == 2 => {
                if let Err(e) = vfs.delete(parts[1]) {
                    println!("{}", format!("error: {}", e).red());
                }
            }

            "stat" if parts.len() == 2 => match vfs.metadata(parts[1]) {
                Ok(meta) => {
                    println!("{}", "─ metadata ─".bright_magenta().bold());
                    println!("size: {}", meta.size);
                    println!("created_at: {}", meta.created_at);
                    println!("modified_at: {}", meta.modified_at);
                    println!("file: {}", meta.is_file);
                    println!("dir: {}", meta.is_dir);
                }
                Err(e) => println!("{}", format!("error: {}", e).red()),
            },

            "truncate" if parts.len() == 2 => match vfs.open(parts[1]) {
                Ok(mut file) => {
                    if let Err(e) = file.truncate() {
                        println!("{}", format!("error: {}", e).red());
                    }
                }
                Err(e) => println!("{}", format!("error: {}", e).red()),
            },

            "cd" if parts.len() == 2 => {
                if let Err(e) = vfs.cd(parts[1]) {
                    println!("{}", format!("error: {}", e).red());
                }
            }

            "exit" => break,

            _ => {
                println!("{}", "unknown command".red());
            }
        }
    }
}
