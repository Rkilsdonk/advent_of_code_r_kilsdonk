use std::fs::File;
use std::io::Read;

pub fn day_3(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let mut lenset = false;
            let mut len = 0;
            let splitvec = buf.split("\n");
            let mut binvec = Vec::<i32>::new();
            let mut totalseen = 0;
            for chars in splitvec {
                totalseen += 1;
                let mut thislen = 0;
                for char in chars.chars() {
                    thislen += 1;
                    match char {
                        '.' => binvec.push(0),
                        '#' => binvec.push(1),
                        c => {
                            println!("Invalid object: {c}");
                            return;
                        }
                    }
                }
                if !lenset {
                    len = thislen;
                    lenset = true;
                } else if thislen != len {
                    println!("Invalid format: {len}, {thislen},{chars},{totalseen}");
                    return;
                }
            }
            let mut squarecount = 0;
            for index in 0..binvec.len() {
                if binvec[index] == 1 {
                    for offset in 1..(len - index % len) {
                        if binvec.len() > (index + offset * len + offset) {
                            squarecount += binvec[index]
                                & binvec[index + offset]
                                & binvec[index + offset * len]
                                & binvec[index + offset * len + offset]
                        }
                    }
                }
            }
            println!("Day_3_1: {squarecount}");
            squarecount = 0;
            for index in 0..binvec.len() {
                if binvec[index] == 1 {
                    for offset in 1..(len - index % len) {
                        for vertoffset in 0..(index % len + 1) {
                            if binvec.len() > index + vertoffset * len + offset * len - vertoffset {
                                squarecount += binvec[index]
                                    & binvec[index + offset + vertoffset * len]
                                    & binvec[index + vertoffset * len + offset * len + offset
                                        - vertoffset]
                                    & binvec[index + offset * len - vertoffset]
                            }
                        }
                    }
                }
            }
            println!("Day_3_2: {squarecount}");
        }

        Err(err) => {
            println!("Failed to read day_3: {err}")
        }
    }
}
