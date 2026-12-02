use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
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
            let mut finals_a: Vec<(i64, i32)> = [(0, 0), (0, 0), (0, 0)].to_vec();
            let mut finals_b: Vec<(i64, i32)> =
                [(0, i32::MAX), (0, i32::MAX), (0, i32::MAX)].to_vec();

            for i in results {
                if i.1 > finals_a[2].1 {
                    if i.1 > finals_a[1].1 {
                        if i.1 > finals_a[0].1 {
                            finals_a.insert(0, i);
                            finals_a.remove(3);
                        } else {
                            finals_a.insert(1, i);
                            finals_a.remove(3);
                        }
                    } else {
                        finals_a.insert(2, i);
                        finals_a.remove(3);
                    }
                }
                if i.1 < finals_b[2].1 {
                    if i.1 < finals_b[1].1 {
                        if i.1 < finals_b[0].1 {
                            finals_b.insert(0, i);
                            finals_b.remove(3);
                        } else {
                            finals_b.insert(1, i);
                            finals_b.remove(3);
                        }
                    } else {
                        finals_b.insert(2, i);
                        finals_b.remove(3);
                    }
                }
            }
            let result = finals_a[0].0 * finals_a[1].0 * finals_a[2].0;
            println!("Day_1_1 answer:{result}");

            let result2 = finals_b[0].0 * finals_b[1].0 * finals_b[2].0;
            println!("Day_1_2 answer:{result2}")
        }

        Err(err) => {
            println!("Failed to read day_1_1: {err}")
        }
    }
}
pub fn day_2(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let mut numericized = Vec::new();
            for char in buf.clone().chars() {
                numericized.push(match char {
                    'r' => 0,
                    'o' => 1,
                    'y' => 2,
                    'g' => 3,
                    'b' => 4,
                    'v' => 5,
                    _ => {
                        println!("Failed to read input for day_2, skipping");
                        return;
                    }
                })
            }
            let mut pos = 0;
            let mut sum = 0;
            for num in numericized {
                let mut nextval = i32::rem_euclid(num-pos, 6);
                if nextval == 0 {
                    nextval = 6;
                }
                sum += nextval;
                pos=num;
                       }
            println!("Day_2_1:{sum}");
            let mut counts = vec![0,0,0,0,0,0];
            for char in buf.clone().chars() {
                match char {
                    'r' => counts[0]+=1,
                    'o' => counts[1]+=1,
                    'y' => counts[2]+=1,
                    'g' => counts[3]+=1,
                    'b' => counts[4]+=1,
                    'v' => counts[5]+=1,
                    _ => {
                        println!("Failed to read input for day_2, skipping");
                        return;
                    }
                }
            }
            let len=counts.len();
            sum=6*counts[0];
            let mut flag=false;
            for n in 1..6{
                if counts[n]!=0 && !flag{
                    flag=true;
                    sum-=i32::try_from(6-n).unwrap_or(0);
                }
                sum+=counts[n]*6
            }
            println!("Day_2_2:{sum}");

        }
        Err(err) => {
            println!("Failed to read day_2: {err}")
        }
      
    }
}
