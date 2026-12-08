use std::io::Read;

use std::fs::File;

pub fn day_8(mut input: File) -> () {
    //ids are just 3 digits, so using map patterns is totally workable
    //file is small enough to read as a string
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let mut lines=buf.lines();
            let basestr=lines.nth(0).unwrap().trim_start_matches("Seed: ");
            let mut offset:usize=lines.nth(0).unwrap().trim_start_matches("Password start: ").parse().unwrap();
            let len:usize=lines.nth(0).unwrap().trim_start_matches("Password length: ").parse().unwrap();
            let mut workingstring=basestr.to_string();
            let mut n=1;
            while workingstring.len()<(offset+len) {
                
                let copyslice=workingstring[n-1..((2*n)-1)].to_owned();
                for char in copyslice.chars().rev(){
                    workingstring.push(char);
                }
                n+=1;
            }
            let password=&workingstring[offset-1..offset-1+len];
            println!("Day_8_1:{password}");
            offset+=100000000000000;
            //part 2 requires a closed for solution, or a big optimization, requires N~10^7
            workingstring.clear();
            for mut index in offset-1..offset+len-1{
                while index>=basestr.len() 
                {
                    let generatednumber=index-basestr.len();
                    //triangular numbers are (n^2+n)/2=y for integer n, solve for y 
                    //n^2+n-2*y=0
                    //using quadratic you get -1+sqrt(1+8y)
                    let triangularnumberindexbelowy=((1+8*generatednumber).isqrt()-1)/2;
                    let offsetfromthatnumber=generatednumber-((triangularnumberindexbelowy)*(triangularnumberindexbelowy+1))/2;
                    index=2*(triangularnumberindexbelowy)-offsetfromthatnumber;

                }
                workingstring.push(basestr.chars().nth(index).unwrap());
            }
            println!("Day_8_2:{workingstring}");
        }

        Err(err) => {
            println!("Failed to read day_8: {err}")
        }
    }
}
