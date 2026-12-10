use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use advent_of_code_r_kilsdonk::{day_9, day_10};
use advent_of_code_r_kilsdonk::{day_1::day_1, day_2::day_2, day_3::day_3,day_4::day_4,day_5::day_5,day_6::day_6,day_7::day_7,day_8::day_8};
fn main() {
    let targets= File::open("targets.txt");
    match targets {
        Ok(targets)=>{
            let mut buf_reader = BufReader::new(targets);
            let mut buf=String::new();
            let mut nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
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
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_2input=File::open(& buf);
                            match day_2input {
                                Ok(day2file)=>{day_2(day2file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_3input=File::open(& buf);
                            match day_3input {
                                Ok(day3file)=>{day_3(day3file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_4input=File::open(& buf);
                            match day_4input {
                                Ok(day4file)=>{day_4(day4file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_5input=File::open(& buf);
                            match day_5input {
                                Ok(day5file)=>{day_5(day5file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_6input=File::open(& buf);
                            match day_6input {
                                Ok(day6file)=>{day_6(day6file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_7input=File::open(& buf);
                            match day_7input {
                                Ok(day7file)=>{day_7(day7file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day_8input=File::open(& buf);
                            match day_8input {
                                Ok(day8file)=>{day_8(day8file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day9input=File::open(& buf);
                            match day9input {
                                Ok(day9file)=>{day_9::day_9(day9file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
                        Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
                    }
                }
                Err(error)=>{println!("Problem reading path or path does not exist{error}, skipping:")}
            }
            buf.clear();
            nexttarget=buf_reader.read_line(&mut buf);
            buf=buf.trim_end().to_string();
            match nexttarget {
                Ok(_)=>{
                    match fs::exists(&buf){
                        Ok(true)=>{
                            let day10input=File::open(& buf);
                            match day10input {
                                Ok(day10file)=>{day_10::day_10(day10file);}
                                Err(error)=>{println!("Problem reading opening path {error}, skipping:")}
                            }
                        }
                        Ok(false)=>{println!("Path does not exist, skipping:{buf}")}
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
