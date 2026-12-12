use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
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
            let mut runningtotal: usize = 1;
            let mut distancemapset = Vec::new();
            for matrix in problemset.clone() {
                let mut distancemaps: Vec<Vec<Vec<usize>>> = Vec::new();
                let mut robotlist: Vec<(usize, usize)> = Vec::new();
                for y in 0..matrix.len() {
                    for x in 0..matrix[y].len() {
                        if matrix[y][x] == Cell::Shelter {
                            //calculate distances
                            let mut thismap: Vec<Vec<usize>> =
                                vec![vec![usize::MAX; matrix[y].len()]; matrix.len()];
                            thismap[y][x] = 0;
                            let mut liveset: Vec<(usize, usize)> = Vec::new();
                            liveset.push((y, x));
                            while !liveset.is_empty() {
                                let mut newset = Vec::new();
                                for (y, x) in liveset {
                                    let nexttotal = thismap[y][x] + 1;
                                    if matrix[y + 1][x] != Cell::Crystal
                                        && thismap[y + 1][x] > nexttotal
                                    {
                                        thismap[y + 1][x] = nexttotal;
                                        newset.push((y + 1, x));
                                    }
                                    if matrix[y - 1][x] != Cell::Crystal
                                        && thismap[y - 1][x] > nexttotal
                                    {
                                        thismap[y - 1][x] = nexttotal;
                                        newset.push((y - 1, x));
                                    }
                                    if matrix[y][x + 1] != Cell::Crystal
                                        && thismap[y][x + 1] > nexttotal
                                    {
                                        thismap[y][x + 1] = nexttotal;
                                        newset.push((y, x + 1));
                                    }
                                    if matrix[y][x - 1] != Cell::Crystal
                                        && thismap[y][x - 1] > nexttotal
                                    {
                                        thismap[y][x - 1] = nexttotal;
                                        newset.push((y, x - 1));
                                    }
                                }
                                liveset = newset;
                            }
                            distancemaps.push(thismap);
                        } else if matrix[y][x] == Cell::Robot {
                            robotlist.push((y, x));
                        }
                    }
                }
                let mut distancepairs: Vec<Vec<usize>> = Vec::new();
                for robot in robotlist {
                    let mut realdistance = Vec::new();
                    for matrix in &distancemaps {
                        realdistance.push(matrix[robot.0][robot.1]);
                    }
                    distancepairs.push(realdistance);
                }
                distancemapset.push(distancemaps);
                //maps are disconnected, because we are nice here
                let mut localtotal = 0;
                for a in distancepairs {
                    for b in a {
                        if b != usize::MAX {
                            localtotal += b;
                        }
                    }
                }
                println!("Partial result {localtotal}");
                runningtotal *= localtotal;
            }
            println!("Day_10_1:{runningtotal}");
            runningtotal = 1;

            for (matrix, distancemaps) in problemset.iter().zip(distancemapset) {
                let mut startset: Vec<[usize; 2]> = Vec::new();
                let mut endset: Vec<[usize; 2]> = Vec::new();
                for y in 0..matrix.len() {
                    for x in 0..matrix[y].len() {
                        if matrix[y][x] == Cell::Robot {
                            startset.push([y, x]);
                        }
                        if matrix[y][x] == Cell::Shelter {
                            endset.push([y, x]);
                        }
                    }
                }
                let mut foundset: HashMap<Vec<[usize; 2]>, usize> = HashMap::new();
                let mut newset: BinaryHeap<(Reverse<usize>, Vec<[usize; 2]>)> =
                    BinaryHeap::new();
                foundset.insert(startset.clone(), 0);
                let heuristicvalue = heuristic(&distancemaps, &startset);
                newset.push((Reverse(0 + heuristicvalue), startset));
                let directions: Vec<[isize; 2]> = vec![[0, 1], [0, -1], [1, 0], [-1, 0]];
                while !newset.is_empty() && !foundset.contains_key(&endset) {
                    let position = newset.pop().unwrap();
                    let realdistance=foundset.get(&position.1).unwrap().clone();
                    for direction in &directions {
                        let steppedvector: Vec<[usize; 2]> = position
                            .1
                            .iter()
                            .map(|positionvector| {
                                let newposition: [usize; 2] = [
                                    (direction[0]
                                        .strict_add(positionvector[0].try_into().unwrap()))
                                    .try_into()
                                    .unwrap(),
                                    direction[1]
                                        .strict_add(positionvector[1].try_into().unwrap())
                                        .try_into()
                                        .unwrap(),
                                ];
                                if matrix[newposition[0]][newposition[1]] == Cell::Crystal {
                                    *positionvector
                                } else {
                                    newposition
                                }
                            })
                            .collect();
                        if foundset.get(&steppedvector).is_none_or(|founddistance|{*founddistance>(realdistance+1)}) {
                            newset.push((
                                Reverse(realdistance + heuristic(&distancemaps, &steppedvector)),
                                steppedvector.clone(),
                                
                            ));                            
                            foundset.insert(steppedvector, realdistance+1);

                        }
                    }
                }

                let thisvalue = foundset.get(&endset).unwrap();
                runningtotal *= thisvalue;
                println!("Intermediate values:{thisvalue}")
            }
            println!("Day_10_2:{runningtotal}");
        }

        Err(err) => {
            println!("Failed to read day_10: {err}")
        }
    }
}

fn heuristic(distancemaps: &Vec<Vec<Vec<usize>>>, positionlist: &Vec<[usize; 2]>) -> usize {
    let mut heuristic: usize = 0;
    for (position, map) in positionlist.iter().zip(distancemaps.iter()) {
        let mut minimum: usize = usize::MAX;

        if map[position[0]][position[1]] < minimum {
            minimum = map[position[0]][position[1]];
        } else {
            println!("Mispair");
        }
        if heuristic < minimum {
            heuristic = minimum;
        }
    }
    heuristic
}
#[derive(Copy, Clone, PartialEq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}
