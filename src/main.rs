use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use advent_of_code_r_kilsdonk::{day_1};
fn main() {
    let targets= File::open("targets.txt");
    match targets {
        Ok(targets)=>{
            let mut buf_reader = BufReader::new(targets);
            let mut buf=String::new();
            let nexttarget=buf_reader.read_line(&mut buf);
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_1_1input=File::open(& buf);
                            match day_1_1input {
                                Ok(day1_1file)=>{day_1(day1_1file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            ()
        }
        Err(error)=>{println!("Problem parsing versions{error}")}
    };    
}   
