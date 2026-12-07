use std::fs::File;
use std::io::Read;
pub fn day_4(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let count: usize = buf
                .clone()
                .split("\n")
                .map(|string| -> usize {
                    let mut size: usize = 1;
                    for _ in string.chars() {
                        let mut instructionset = Vec::new();
                        for _ in 0..size {
                            instructionset.push('?');
                        }
                        let mut instructionsetvalid = true;
                        for (index, value) in string.char_indices() {
                            if value != '?' {
                                if instructionset[index % size] == '?' {
                                    instructionset[index % size] = value;
                                } else if instructionset[index % size] != value {
                                    instructionsetvalid = false;
                                }
                            }
                        }
                        if instructionsetvalid {
                            return size;
                        } else {
                            size += 1;
                        }
                    }

                    return string.chars().count();
                })
                .sum();
            println!("Day_4_1:{count}");
            let mut result = 1;
            let mut size: usize = 1;
            let filtered: String = buf.chars().filter(|char| *char != '\n').collect();
            for _ in filtered.chars() {
                let mut instructionset = Vec::new();
                for _ in 0..size {
                    instructionset.push('?');
                }
                let mut instructionsetvalid = true;
                for (index, value) in filtered.char_indices() {
                    if value != '?' {
                        if instructionset[index % size] == '?' {
                            instructionset[index % size] = value;
                        } else if instructionset[index % size] != value {
                            instructionsetvalid = false;
                        }
                    }
                }
                if instructionsetvalid {
                    result = size;
                    break;
                } else {
                    size += 1;
                }
            }
            println!("Day_4_2:{result}");
        }

        Err(err) => {
            println!("Failed to read day_4: {err}")
        }
    }
}
