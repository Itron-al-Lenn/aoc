use std::collections::HashMap;

use advent_of_utils::{AocOption, Solution};
use lib::parser::by_line;

#[derive(Clone)]
pub struct Day07;

impl Solution for Day07 {
    fn part1(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let arena = parse_commands_day7(parsed_input);
        arena.get_solution_day1().into()
    }

    fn part2(&self, input: String) -> AocOption {
        let parsed_input = by_line(input);
        let arena = parse_commands_day7(parsed_input);
        arena.get_solution_day2().into()
    }
}

struct DirArena {
    dirs: Vec<Directory>,
}

struct Directory {
    size: i32,
    subdirectories: HashMap<String, usize>,
    files: HashMap<String, usize>,
    parent: Option<usize>,
}

impl DirArena {
    pub fn new() -> Self {
        Self {
            dirs: vec![Directory {
                size: 0,
                subdirectories: HashMap::new(),
                files: HashMap::new(),
                parent: None,
            }],
        }
    }

    fn add_subdir(&mut self, parent_id: usize, name: String) {
        let new_id = self.dirs.len();
        self.dirs[parent_id].subdirectories.insert(name, new_id);
        self.dirs.push(Directory {
            size: 0,
            subdirectories: HashMap::new(),
            files: HashMap::new(),
            parent: Some(parent_id),
        })
    }

    fn calc_size(&mut self) {
        for i in (0..self.dirs.len()).rev() {
            self.dirs[i].size = self.dirs[i].get_final_size(&self.dirs);
        }
    }

    fn get_solution_day1(&self) -> i32 {
        self.dirs
            .iter()
            .map(|dir| -> i32 { dir.size })
            .filter(|s| *s <= 100000)
            .sum()
    }

    fn get_solution_day2(&self) -> i32 {
        let needed_size = self.dirs[0].size - 40000000;
        self.dirs
            .iter()
            .map(|dir| -> i32 { dir.size })
            .filter(|s| *s >= needed_size)
            .min()
            .unwrap_or(0)
    }
}

impl Directory {
    fn get_final_size(&self, all_dirs: &[Directory]) -> i32 {
        let files_size: i32 = self.files.values().map(|&size| size as i32).sum();

        let subdirs_size: i32 = self
            .subdirectories
            .values()
            .map(|&dir_id| all_dirs[dir_id].size)
            .sum();

        files_size + subdirs_size
    }
}

enum Commands {
    Ls,
    Cd,
}

fn parse_commands_day7(input: Vec<String>) -> DirArena {
    let mut arena = DirArena::new();
    let mut current_id = 0;
    let mut current_command: Option<Commands> = None;

    for line in input {
        if line.starts_with('$') {
            match line.split_whitespace().nth(1) {
                Some("cd") => current_command = Some(Commands::Cd),
                Some("ls") => current_command = Some(Commands::Ls),
                Some(c) => panic!("Got an command other than cd and ls: {}", c),
                None => panic!("Somehow expected a command but could not get the 2nd word"),
            }
        }
        match current_command {
            Some(Commands::Cd) => {
                let target = line.split_whitespace().nth(2);
                match target {
                    Some("/") => current_id = 0,
                    Some("..") => {
                        current_id = arena.dirs[current_id].parent.unwrap();
                    }
                    Some(name) => {
                        current_id = *arena.dirs[current_id]
                            .subdirectories
                            .get(name)
                            .expect("Directory not found");
                    }
                    None => panic!("Could not get name when cd"),
                }
            }
            Some(Commands::Ls) => {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.is_empty() {
                    panic!("Empty line while processing ls");
                }

                match parts[0] {
                    "$" => continue,
                    "dir" => {
                        if parts.len() < 2 {
                            panic!("Dir entry without name");
                        }
                        arena.add_subdir(current_id, parts[1].to_string());
                    }
                    size => {
                        if parts.len() < 2 {
                            panic!("File entry without name");
                        }
                        let size: usize = size.parse().expect("Failed to parse file size");
                        arena.dirs[current_id]
                            .files
                            .insert(parts[1].to_string(), size);
                    }
                }
            }
            None => {
                if !line.is_empty() {
                    panic!("Line without command context: {}", line);
                }
            }
        }
    }
    arena.calc_size();
    arena
}
