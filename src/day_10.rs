use std::collections::HashSet;
use std::io::Read;

use std::fs::File;

pub fn day_10(mut input: File) -> () {
    //ids are just 3 digits, so using map patterns is totally workable
    //file is small enough to read as a string
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let mut problemset: Vec<Vec<Vec<Cell>>> = Vec::new();
            let mut workingmatrix: Vec<Vec<Cell>> = Vec::new();
            for line in buf.lines() {
                if line.eq("") {
                    problemset.push(workingmatrix);
                    workingmatrix = Vec::new();
                } else {
                    let mut workingline = Vec::new();
                    for char in line.chars() {
                        match char {
                            '#' => {
                                workingline.push(Cell::Crystal);
                            }
                            '.' => {
                                workingline.push(Cell::Path);
                            }
                            '@' => {
                                workingline.push(Cell::Robot);
                            }
                            'S' => {
                                workingline.push(Cell::Shelter);
                            }
                            _ => {
                                println!("improper format");
                                return;
                            }
                        }
                    }
                    workingmatrix.push(workingline)
                }
            }
            problemset.push(workingmatrix);
            let mut runningtotal:usize = 1;
            for matrix in problemset {
                let mut distancemaps: Vec<Vec<Vec<usize>>> = Vec::new();
                let mut shelterlist:Vec<(usize,usize)>=Vec::new();
                for y in 0..matrix.len() {
                    for x in 0..matrix[y].len() {
                        if matrix[y][x] == Cell::Robot {
                            //calculate distances
                            let mut thismap: Vec<Vec<usize>> =
                                vec![vec![usize::MAX; matrix[y].len()]; matrix.len()];
                            thismap[y][x] = 0;
                            let mut liveset:Vec<(usize,usize)>=Vec::new();
                            liveset.push((y,x));
                            while !liveset.is_empty() {
                                let mut newset=Vec::new();
                                for (y,x) in liveset{
                                    let nexttotal=thismap[y][x]+1;
                                    if matrix[y+1][x]!=Cell::Crystal && thismap[y+1][x]>nexttotal{
                                        thismap[y+1][x]=nexttotal;
                                        newset.push((y+1,x));
                                    }
                                    if matrix[y-1][x]!=Cell::Crystal && thismap[y-1][x]>nexttotal{
                                        thismap[y-1][x]=nexttotal;
                                        newset.push((y-1,x));
                                    }
                                    if matrix[y][x+1]!=Cell::Crystal && thismap[y][x+1]>nexttotal{
                                        thismap[y][x+1]=nexttotal;
                                        newset.push((y,x+1));
                                    }
                                    if matrix[y][x-1]!=Cell::Crystal && thismap[y][x-1]>nexttotal{
                                        thismap[y][x-1]=nexttotal;
                                        newset.push((y,x-1));
                                    }
                                }
                                liveset=newset;
                            }
                            distancemaps.push(thismap);
                        } else if matrix[y][x]==Cell::Shelter{
                            shelterlist.push((y,x));
                        }
                    }
                }
                let mut distancepairs:Vec<Vec<usize>>=Vec::new();
                for shelter in shelterlist{
                    let mut realdistance=Vec::new();
                    for matrix in &distancemaps{
                        realdistance.push(matrix[shelter.0][shelter.1]);
                    }
                    distancepairs.push(realdistance);
                }
                //maps are disconnected, because we are nice here
                let mut localtotal=0;
                for a in distancepairs{
                    for b in a{
                        if b!=usize::MAX {
                            localtotal+=b;
                        }
                    }   
                }
                println!("Partial result {localtotal}");                
                runningtotal*=localtotal;
            }
            println!("Day_10_1:{runningtotal}")
        }

        Err(err) => {
            println!("Failed to read day_10: {err}")
        }
    }
}
#[derive(Copy, Clone, PartialEq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}
