use std::fs::File;
use std::io::Read;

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
                let mut nextval = i32::rem_euclid(num - pos, 6);
                if nextval == 0 {
                    nextval = 6;
                }
                sum += nextval;
                pos = num;
            }
            println!("Day_2_1:{sum}");
            let mut counts = vec![0, 0, 0, 0, 0, 0];
            for char in buf.clone().chars() {
                match char {
                    'r' => counts[0] += 1,
                    'o' => counts[1] += 1,
                    'y' => counts[2] += 1,
                    'g' => counts[3] += 1,
                    'b' => counts[4] += 1,
                    'v' => counts[5] += 1,
                    _ => {
                        println!("Failed to read input for day_2, skipping");
                        return;
                    }
                }
            }
            sum = 6 * counts[0];
            let mut flag = false;
            for n in 1..6 {
                if counts[n] != 0 && !flag {
                    flag = true;
                    sum -= i32::try_from(6 - n).unwrap_or(0);
                }
                sum += counts[n] * 6
            }
            println!("Day_2_2:{sum}");
        }
        Err(err) => {
            println!("Failed to read day_2: {err}")
        }
    }
}
