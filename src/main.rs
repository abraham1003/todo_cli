use std::{fs, io::{self, BufRead, Write}};
use anyhow::bail;
use clap::{Parser, Subcommand};
use serde::{Serialize, Deserialize};

#[derive(Parser)]
#[command(name = "todo")]
#[command(version = "1.0")]
#[command(about = "CLI todo tracker", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands
}

#[derive(Subcommand)]
enum Commands {
    Add {description: String},
    List,
    Done {id: i64},
    Remove {id: i64},
}

#[derive(Serialize, Deserialize, Debug)]
struct Entry {
    id: i64,
    description: String,
    status: String
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { description } => {
            if fs::exists("todo.txt")? {
                let mut file = fs::OpenOptions::new()
                    .append(true)
                    .open("todo.txt")?;

                let id = find_latest_id()?;
                let content = Entry {
                    id: id + 1,
                    description,
                    status: "ongoing".to_string()
                };

                let serialized = serde_json::to_string(&content)?;
                writeln!(file, "{serialized}")?;    


            } else {
                let mut file = fs::File::create("todo.txt")?;
                let content = Entry {
                    id: 0,
                    description,
                    status: "ongoing".to_string()
                };

                let serialized = serde_json::to_string(&content)?;
                writeln!(file, "{serialized}")?;
            }
        }

        Commands::List => {
            let file = fs::File::open("todo.txt")?;
            let reader = io::BufReader::new(file);

            let lines_vec = reader
                .lines()
                .filter_map(|line| line.ok())
                .collect::<Vec<String>>();

            for lines in lines_vec {
                println!("{}", lines);
            }
        }

        Commands::Done { id } => {
            let file = fs::File::open("todo.txt")?;

            let reader = io::BufReader::new(&file);
            let mut entry_vec = reader
                .lines()
                .map(|line| {
                    let line = line?;
                    let entry: Entry = serde_json::from_str(&line)?;
                    Ok(entry)
                })
                .collect::<anyhow::Result<Vec<Entry>>>()?;
                
            let mut found = false;

            for entry in &mut entry_vec {
                if entry.id == id {
                    entry.status = "done".to_string();
                    found = true;
                }
            }

            if !found {
                bail!("No entry found with given id");
            }

            let mut file = fs::File::create("todo.txt")?;
            for entry in entry_vec {
                let serialized = serde_json::to_string(&entry)?;
                writeln!(file, "{serialized}")?;
            }


        }

        Commands::Remove { id } => {
            let file = fs::File::open("todo.txt")?;

            let reader = io::BufReader::new(&file);
            let mut entry_vec = reader
                .lines()
                .map(|line| {
                    let line = line?;
                    let entry: Entry = serde_json::from_str(&line)?;
                    Ok(entry)
                })
                .collect::<anyhow::Result<Vec<Entry>>>()?;
            
            let org_len = entry_vec.len();

            entry_vec.retain(|entry| entry.id != id);
            
            if org_len == entry_vec.len() {
                bail!("No entry found with given id");
            }

            let mut file = fs::File::create("todo.txt")?;
            for entry in entry_vec {
                let serialized = serde_json::to_string(&entry)?;
                writeln!(file, "{serialized}")?;
            }
        }
    }

    Ok(())

}

fn find_latest_id() -> anyhow::Result<i64> {
    let file = fs::File::open("todo.txt")?;
    let reader = io::BufReader::new(file);

    let line_vec = reader
        .lines()
        .filter_map(|line| line.ok())
        .collect::<Vec<String>>();

    let last_line = &line_vec[line_vec.len() - 1];
    let to_entry: Entry = serde_json::from_str(last_line)?;
    let id = to_entry.id;

    Ok(id)
}