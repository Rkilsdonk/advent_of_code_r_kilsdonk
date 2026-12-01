use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read};
pub fn day_1(mut input: File) -> () {
    //ids are just 3 digits, so using map patterns is totally workable
    //file is small enough to read as a string
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let data = buf.split("\n").map(|num| num.parse::<i64>().unwrap_or(-1));
            let mut results = HashMap::new();
            for i in data {
                let item = results.entry(i).or_insert(0);
                *item += 1;
            }
            let mut finals_A: Vec<(i64, i32)> = [(0, 0), (0, 0), (0, 0)].to_vec();                        
            let mut finals_B: Vec<(i64, i32)> = [(0, i32::MAX), (0, i32::MAX), (0, i32::MAX)].to_vec();

            for i in results {
                if (i.1 > finals_A[2].1) {
                    if (i.1 > finals_A[1].1) {
                        if (i.1 > finals_A[0].1) {
                            finals_A.insert(0, i);
                            finals_A.remove(3);
                        } else {
                            finals_A.insert(1, i);
                            finals_A.remove(3);
                        }
                    } else {
                        finals_A.insert(2, i);
                        finals_A.remove(3);
                    }
                }
                if (i.1 < finals_B[2].1) {
                    if (i.1 < finals_B[1].1) {
                        if (i.1 < finals_B[0].1) {
                            finals_B.insert(0, i);
                            finals_B.remove(3);
                        } else {
                            finals_B.insert(1, i);
                            finals_B.remove(3);
                        }
                    } else {
                        finals_B.insert(2, i);
                        finals_B.remove(3);
                    }
                }
            }
            let result=finals_A[0].0*finals_A[1].0*finals_A[2].0;
            println!("Day_1_1 answer:{result}");

            
            let result2=finals_B[0].0*finals_B[1].0*finals_B[2].0;
            println!("Day_1_2 answer:{result2}")

        }

        Err(err) => {
            println!("Failed to read day_1_1: {err}")
        }
    }
}
