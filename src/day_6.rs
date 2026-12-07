use std::cmp::Ordering::Greater;

use std::cmp::Ordering::Less;
use std::collections::{HashSet,HashMap};
use std::fs::File;
use std::io::Read;
pub fn day_6(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let mut adjacencygraph: HashMap<usize, HashSet<usize>> = HashMap::new();
            let lines = buf.split("\n");
            for line in lines {
                let string = line.to_string();
                let mut split = string.split("-");
                let (first, second) = (split.next(), split.next());
                match (first, second) {
                    (Some(first), Some(second)) => {
                        let firstval = usize::from_str_radix(first, 10);
                        match firstval {
                            Ok(firstval) => {
                                let secondvals: Vec<_> = second
                                    .to_string()
                                    .split(",")
                                    .map(|x| usize::from_str_radix(x, 10))
                                    .collect();
                                for item in secondvals {
                                    match item {
                                        Ok(item) => {
                                            let mut active = adjacencygraph
                                                .entry(firstval)
                                                .or_insert(HashSet::new());
                                            active.insert(item);
                                            active = adjacencygraph
                                                .entry(item)
                                                .or_insert(HashSet::new());
                                            active.insert(firstval);
                                        }
                                        Err(_) => {}
                                    }
                                }
                            }
                            Err(_) => {}
                        }
                    }
                    (None, None) => {}
                    _ => {
                        //println!("Format Error day_6")
                    }
                }
            }
            let mut index = 0;
            for (key, value) in adjacencygraph.iter() {
                if value.len() == 2 {
                    index = *key;
                    break;
                }
            }
            let diag = match ripdiag(&adjacencygraph, index, None) {
                Some(value) => value,
                None => return,
            };
            if diag.len() % 2 == 0 {
                println!("Day_6 graph not odd sided square")
            } else {
                let midpointindex = diag.len() / 2;
                let midpointlabel = diag[midpointindex];
                println!("Day_6_1:{midpointlabel}");
                println!()
            }
            let mut diagslicing: Vec<Vec<usize>> = Vec::new();
            diagslicing.push(vec![index]);
            let mut lastindex = index;
            let mut newindex: Option<&usize> =
                adjacencygraph.get(&index).and_then(|set| set.iter().nth(0));
            let mut flag = true;
            while let Some(newindexval) = newindex {
                let hint = { adjacencygraph.get(newindexval) }
                    .and_then(|set| {
                        if set.len() == 2 {
                            if flag {
                                return None;
                            } else {
                                return Some(&lastindex);
                            }
                        } else if flag {
                            set.iter()
                                .filter(|hintcandidate| **hintcandidate != lastindex)
                                .min_by(|a, b| {
                                    let seta = adjacencygraph.get(*a);
                                    let setb = adjacencygraph.get(*b);
                                    match (seta, setb) {
                                        (Some(seta), Some(setb)) => {
                                            return seta.len().cmp(&setb.len());
                                        }
                                        (None, None) => {
                                            return Less;
                                        }
                                        (Some(_), None) => {
                                            return Less;
                                        }
                                        (None, Some(_)) => {
                                            return Greater;
                                        }
                                    }
                                })
                        } else {
                            return Some(&lastindex);
                        }
                    })
                    .cloned();
                diagslicing.push(match ripdiag(&adjacencygraph, *newindexval, hint) {
                    Some(value) => value,
                    None => return,
                });
                newindex = adjacencygraph.get(newindexval).and_then(|set| {
                    if set.len() == 2 {
                        if !flag {
                            return None;
                        } else {
                            flag = false;
                            return set.iter().filter(|value| **value != lastindex).nth(0);
                        }
                    } else {
                        for val in set.iter() {
                            let thisvalsset = adjacencygraph.get(val);
                            match thisvalsset {
                                Some(valset) => {
                                    if valset.len() < 4 && *val != lastindex {
                                        return Some(val);
                                    }
                                }
                                None => {}
                            }
                        }
                        None
                    }
                });
                lastindex = *newindexval;
            }
            let mut coordsof1: (i32, i32) = (0, 0);
            let mut coordsof2: (i32, i32) = (0, 0);
            let mut coordsof3: (i32, i32) = (0, 0);
            let mut coordsof2026: (i32, i32) = (0, 0);
            diag.len();
            let midpoint = (diag.len()) - 1;
            for (acoord, vector) in diagslicing.iter().enumerate() {
                for (bcoord, value) in vector.iter().enumerate() {
                    if *value == 1 {
                        if acoord < (midpoint) {
                            coordsof1 = (
                                (bcoord).try_into().unwrap(),
                                (acoord - bcoord).try_into().unwrap(),
                            )
                        } else {
                            coordsof1 = (
                                ((acoord + bcoord) - midpoint).try_into().unwrap(),
                                (midpoint - bcoord).try_into().unwrap(),
                            )
                        }
                    }
                    if *value == 2 {
                        if acoord < (midpoint) {
                            coordsof2 = (
                                (bcoord).try_into().unwrap(),
                                (acoord - bcoord).try_into().unwrap(),
                            )
                        } else {
                            coordsof2 = (
                                ((acoord + bcoord) - midpoint).try_into().unwrap(),
                                (midpoint - bcoord).try_into().unwrap(),
                            )
                        }
                    }
                    if *value == 3 {
                        if acoord < (midpoint) {
                            coordsof3 = (
                                (bcoord).try_into().unwrap(),
                                (acoord - bcoord).try_into().unwrap(),
                            )
                        } else {
                            coordsof3 = (
                                ((acoord + bcoord) - midpoint).try_into().unwrap(),
                                (midpoint - bcoord).try_into().unwrap(),
                            )
                        }
                    }
                    if *value == 2026 {
                        if acoord < (midpoint) {
                            coordsof2026 = (
                                (bcoord).try_into().unwrap(),
                                (acoord - bcoord).try_into().unwrap(),
                            )
                        } else {
                            coordsof2026 = (
                                ((acoord + bcoord) - midpoint).try_into().unwrap(),
                                (midpoint - bcoord).try_into().unwrap(),
                            )
                        }
                    }
                }
            }

            let truecoordsof1: (i32, i32) = (47, 30);
            let truecoordsof2: (i32, i32) = (29, 59);
            let truecoordsof3: (i32, i32) = (56, 35);
            let true1_2 = (
                truecoordsof1.0 - truecoordsof2.0,
                truecoordsof1.1 - truecoordsof2.1,
            );
            let _true1_3 = (
                truecoordsof1.0 - truecoordsof3.0,
                truecoordsof1.1 - truecoordsof3.1,
            );
            let _true2_3 = (
                truecoordsof2.0 - truecoordsof3.0,
                truecoordsof2.1 - truecoordsof3.1,
            );
            let our1_2 = (coordsof1.0 - coordsof2.0, coordsof1.1 - coordsof2.1);
            let _our1_3 = (coordsof1.0 - coordsof3.0, coordsof1.1 - coordsof3.1);
            let _our2_3 = (coordsof2.0 - coordsof3.0, coordsof2.1 - coordsof3.1);
            let our1_2026 = (coordsof1.0 - coordsof2026.0, coordsof1.1 - coordsof2026.1);
            let mut swap = false;
            let mut flipx = false;
            let mut flipy = false;

            if our1_2.0.abs() != true1_2.0.abs() {
                swap = true;
            }
            if swap {
                if our1_2.1 != true1_2.0 {
                    flipx = true;
                }
                if our1_2.1 != true1_2.1 {
                    flipy = true;
                } else {
                    if our1_2.0 != true1_2.0 {
                        flipx = true;
                    }
                    if our1_2.1 != true1_2.1 {
                        flipy = true;
                    }
                }
            }
            let _count = adjacencygraph.len();
        
            if our1_2.0.abs() != true1_2.0.abs() {
                swap = true;
            }
            if swap {
                if our1_2.1 != true1_2.0 {
                    flipx = true;
                }
                if our1_2.1 != true1_2.1 {
                    flipy = true;
                } else {
                    if our1_2.0 != true1_2.0 {
                        flipx = true;
                    }
                    if our1_2.1 != true1_2.1 {
                        flipy = true;
                    }
                }
            }
            let mut finalansweroffset = our1_2026;
            if swap {
                finalansweroffset = (our1_2026.1, our1_2026.0);
            }
            if flipx {
                finalansweroffset.0 = finalansweroffset.0 * -1
            }
            if flipy {
                finalansweroffset.1 = finalansweroffset.1 * -1
            }
            let _finalanswer = (
                truecoordsof1.0 - finalansweroffset.0,
                truecoordsof1.1 - finalansweroffset.1,
            );
            println!("Day_6 not quite finished, did the final transformations mannually.")
        }
        Err(err) => {
            println!("Failed to read day_6: {err}")
        }
    }
}

pub(crate) fn ripdiag(
    adjacencygraph: &HashMap<usize, HashSet<usize>>,
    index: usize,
    hint: Option<usize>,
) -> Option<Vec<usize>> {
    let mut diag = Vec::new();
    diag.push(index);
    let diagtest = adjacencygraph.get(&index);
    let emptyset = HashSet::new();
    let mut diagitem = diagtest.unwrap_or(&emptyset).clone();
    match hint {
        Some(hintvalue) => {
            diagitem.remove(&hintvalue);
        }
        None => {}
    }
    let mut diagindex = index;
    while diagitem.len() != 0 {
        let newset = diagitem
            .iter()
            .map(|input| {
                let startset = adjacencygraph.get(&input);
                let emptyset = HashSet::new();
                return startset.unwrap_or(&emptyset).clone();
            })
            .reduce(|a, b| {
                a.intersection(&b)
                    .cloned()
                    .filter(|input| *input != diagindex)
                    .collect()
            });
        match newset {
            Some(newset) => {
                if newset.iter().len() != 1 {
                    return Some(diag);
                }
                let newindex = newset.iter().next();
                match newindex {
                    Some(newindex) => {
                        diag.push(*newindex);
                        diagindex = *newindex;
                        let emptyset = HashSet::new();
                        diagitem = adjacencygraph
                            .get(newindex)
                            .unwrap_or(&emptyset)
                            .clone()
                            .difference(&diagitem)
                            .cloned()
                            .collect();
                        if diagitem.len() == 1 {
                            return Some(diag);
                        }
                    }
                    None => {
                        break;
                    }
                }
            }
            None => {
                break;
            }
        }
    }
    Some(diag)
}
