use std::fs::File;
use std::io::Read;
use std::collections::{self, HashMap,HashSet,VecDeque};
use std::num::ParseIntError;

#[derive(PartialEq, Eq, Hash)]
enum Operation {
A(i32),
TimesA(i32),
DivideA(i32),
AtoB(i32, i32),
Oct,
Bksp,
Nop,
}

pub fn day_5(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let opsnames = buf.split(' ').map(|char| {
                char.chars()
                    .filter(|char| *char != '[' && *char != ']')
                    .collect::<String>()
            });
            let mut opset: HashSet<Operation> = HashSet::new();
            opset.insert(Operation::Nop);
            for name in opsnames {
                if name == "oct" {
                    opset.insert(Operation::Oct);
                } else if name == "bksp" {
                    opset.insert(Operation::Bksp);
                } else if name.chars().nth(0) == Some('*') {
                    let sliced = &name.as_str()[1..];
                    let intvaltry: Result<i32, _> = str::parse(sliced);
                    match intvaltry {
                        Ok(intval) => {
                            opset.insert(Operation::TimesA(intval));
                        }
                        Err(err) => {
                            println!("invalid format day_5:{err}");
                            return;
                        }
                    }
                } else if name.chars().nth(0) == Some('/') {
                    let sliced = &name.as_str()[1..];
                    let intvaltry: Result<i32, _> = str::parse(sliced);
                    match intvaltry {
                        Ok(intval) => {
                            opset.insert(Operation::DivideA(intval));
                        }
                        Err(err) => {
                            println!("invalid format day_5:{err}");
                            return;
                        }
                    }
                } else {
                    let split: Vec<&str> = name.split("->").collect();
                    if split.len() == 1 {
                        let sliced = &name.as_str();
                        let intvaltry: Result<i32, _> = str::parse(sliced);
                        match intvaltry {
                            Ok(intval) => {
                                opset.insert(Operation::A(intval));
                            }
                            Err(err) => {
                                println!("invalid format day_5:{err}");
                                return;
                            }
                        }
                    }
                    if split.len() == 2 {
                        let sliced: Result<Vec<i32>, ParseIntError> =
                            split.iter().map(|value| str::parse::<i32>(value)).collect();

                        match sliced {
                            Ok(intvals) => {
                                if intvals.len() == 2 {
                                    opset.insert(Operation::AtoB(intvals[0], intvals[1]));
                                } else {
                                    println!("invalid format day_5: too many arrows");
                                    return;
                                }
                            }
                            Err(err) => {
                                println!("invalid format day_5:{err}");
                                return;
                            }
                        }
                    }
                }
            }
            let mut resset: HashSet<i32> = HashSet::new();
            let opsetfinal = opset.iter();
            for op in opsetfinal.clone() {
                let op0value = 0;
                let op1value = match op {
                    Operation::A(a) => a,
                    Operation::AtoB(a, b) => {
                        let stringoriginal = op0value.to_string();
                        let stringnew = stringoriginal.replace(&a.to_string(), &b.to_string());
                        let intvaltry: Result<i32, _> = str::parse(&stringnew);
                        &match intvaltry {
                            Ok(intval) => intval,
                            Err(err) => {
                                println!("invalid format day_5:{err}");
                                return;
                            }
                        }
                    }
                    Operation::TimesA(a) => &(op0value * a),
                    Operation::DivideA(a) => &(op0value / a),
                    Operation::Bksp => &(op0value / 10),
                    Operation::Nop => &op0value,
                    Operation::Oct => {
                        let octalstring = format!("{:o}", op0value);
                        let intvaltry: Result<i32, _> = str::parse(&octalstring);
                        &match intvaltry {
                            Ok(intval) => intval,
                            Err(err) => {
                                println!("invalid format day_5:{err}");
                                return;
                            }
                        }
                    }
                };

                for op2 in opsetfinal.clone() {
                    let op2value = match op2 {
                        Operation::A(a) => op1value * 10 + a,
                        Operation::AtoB(a, b) => {
                            let stringoriginal = op1value.to_string();
                            let stringnew = stringoriginal.replace(&a.to_string(), &b.to_string());
                            let intvaltry: Result<i32, _> = str::parse(&stringnew);
                            match intvaltry {
                                Ok(intval) => intval,
                                Err(err) => {
                                    println!("invalid format day_5:{err}");
                                    return;
                                }
                            }
                        }
                        Operation::TimesA(a) => op1value * a,
                        Operation::DivideA(a) => op1value / a,
                        Operation::Bksp => op1value / 10,
                        Operation::Nop => *op1value,
                        Operation::Oct => {
                            let octalstring = format!("{:o}", op1value);
                            let intvaltry: Result<i32, _> = str::parse(&octalstring);
                            match intvaltry {
                                Ok(intval) => intval,
                                Err(err) => {
                                    println!("invalid format day_5:{err}");
                                    return;
                                }
                            }
                        }
                    };
                    for op3 in opsetfinal.clone() {
                        let op3value = match op3 {
                            Operation::A(a) => &(10 * op2value + a),
                            Operation::AtoB(a, b) => {
                                let stringoriginal = op2value.to_string();
                                let stringnew =
                                    stringoriginal.replace(&a.to_string(), &b.to_string());
                                let intvaltry: Result<i32, _> = str::parse(&stringnew);
                                &match intvaltry {
                                    Ok(intval) => intval,
                                    Err(err) => {
                                        println!("invalid format day_5:{err}");
                                        return;
                                    }
                                }
                            }
                            Operation::TimesA(a) => &(op2value * a),
                            Operation::DivideA(a) => &(op2value / a),
                            Operation::Bksp => &(op2value / 10),
                            Operation::Nop => &op2value,
                            Operation::Oct => {
                                let octalstring = format!("{:o}", op2value);
                                let intvaltry: Result<i32, _> = str::parse(&octalstring);
                                &match intvaltry {
                                    Ok(intval) => intval,
                                    Err(err) => {
                                        println!("invalid format day_5:{err}");
                                        return;
                                    }
                                }
                            }
                        };
                        resset.insert(*op3value);
                    }
                }
            }
            let ressetiter = resset.iter();
            let mut sum: i32 = ressetiter.clone().sum();
            println!("Day_5_1:{sum}");
            let mut newset: HashSet<i32> = HashSet::new();
            newset.insert(0);
            let mut queue: VecDeque<i32> = VecDeque::new();
            queue.push_back(0);
            sum = 0;
            while !queue.is_empty() {
                let next = queue.pop_front();
                match next {
                    Some(value) => {
                        for opnext in opsetfinal.clone() {
                            let nextvalue = match opnext {
                                Operation::A(a) => &(10 * value + a),
                                Operation::AtoB(a, b) => {
                                    let stringoriginal = value.to_string();
                                    let stringnew =
                                        stringoriginal.replace(&a.to_string(), &b.to_string());
                                    let intvaltry: Result<i32, _> = str::parse(&stringnew);
                                    &match intvaltry {
                                        Ok(intval) => intval,
                                        Err(err) => {
                                            println!("invalid format day_5:{err}");
                                            return;
                                        }
                                    }
                                }
                                Operation::TimesA(a) => &(value * a),
                                Operation::DivideA(a) => &(value / a),
                                Operation::Bksp => &(value / 10),
                                Operation::Nop => &value,
                                Operation::Oct => {
                                    let octalstring = format!("{:o}", value);
                                    let intvaltry: Result<i32, _> = str::parse(&octalstring);
                                    &match intvaltry {
                                        Ok(intval) => intval,
                                        Err(err) => {
                                            println!("invalid format day_5:{err}");
                                            return;
                                        }
                                    }
                                }
                            };
                            if *nextvalue <= 9999 {
                                if !newset.contains(nextvalue) {
                                    queue.push_back(*nextvalue);
                                    newset.insert(*nextvalue);
                                    sum += nextvalue;
                                }
                            }
                        }
                    }
                    None => {
                        println!("Unreachable");
                        return;
                    }
                }
            }
            println!("Day_5_2:{sum}");
        }
        Err(err) => {
            println!("Failed to read day_5: {err}")
        }
    }
}
