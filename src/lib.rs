use std::cmp::Ordering::{Greater, Less};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::Read;
use std::num::ParseIntError;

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
pub fn day_4(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let count: usize = buf
                .clone()
                .split("\n")
                .map(|string| -> usize {
                    let mut size: usize = 1;
                    for _ in string.chars() {
                        let mut instructionset = Vec::new();
                        for _ in 0..size {
                            instructionset.push('?');
                        }
                        let mut instructionsetvalid = true;
                        for (index, value) in string.char_indices() {
                            if value != '?' {
                                if instructionset[index % size] == '?' {
                                    instructionset[index % size] = value;
                                } else if instructionset[index % size] != value {
                                    instructionsetvalid = false;
                                }
                            }
                        }
                        if instructionsetvalid {
                            return size;
                        } else {
                            size += 1;
                        }
                    }

                    return string.chars().count();
                })
                .sum();
            println!("Day_4_1:{count}");
            let mut result = 1;
            let mut size: usize = 1;
            let filtered: String = buf.chars().filter(|char| *char != '\n').collect();
            for _ in filtered.chars() {
                let mut instructionset = Vec::new();
                for _ in 0..size {
                    instructionset.push('?');
                }
                let mut instructionsetvalid = true;
                for (index, value) in filtered.char_indices() {
                    if value != '?' {
                        if instructionset[index % size] == '?' {
                            instructionset[index % size] = value;
                        } else if instructionset[index % size] != value {
                            instructionsetvalid = false;
                        }
                    }
                }
                if instructionsetvalid {
                    result = size;
                    break;
                } else {
                    size += 1;
                }
            }
            println!("Day_4_2:{result}");
        }

        Err(err) => {
            println!("Failed to read day_4: {err}")
        }
    }
}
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
                        if (acoord < (midpoint)) {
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
                        if (acoord < (midpoint)) {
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
                        if (acoord < (midpoint)) {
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
                        if (acoord < (midpoint)) {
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
            let true1_3 = (
                truecoordsof1.0 - truecoordsof3.0,
                truecoordsof1.1 - truecoordsof3.1,
            );
            let true2_3 = (
                truecoordsof2.0 - truecoordsof3.0,
                truecoordsof2.1 - truecoordsof3.1,
            );
            let our1_2 = (coordsof1.0 - coordsof2.0, coordsof1.1 - coordsof2.1);
            let our1_3 = (coordsof1.0 - coordsof3.0, coordsof1.1 - coordsof3.1);
            let our2_3 = (coordsof2.0 - coordsof3.0, coordsof2.1 - coordsof3.1);
            let our1_2026 = (coordsof1.0 - coordsof2026.0, coordsof1.1 - coordsof2026.1);
            let mut swap = false;
            let mut flipx = false;
            let mut flipy = false;

            if (our1_2.0.abs() != true1_2.0.abs()) {
                swap = true;
            }
            if (swap) {
                if (our1_2.1 != true1_2.0) {
                    flipx = true;
                }
                if (our1_2.1 != true1_2.1) {
                    flipy = true;
                } else {
                    if (our1_2.0 != true1_2.0) {
                        flipx = true;
                    }
                    if (our1_2.1 != true1_2.1) {
                        flipy = true;
                    }
                }
            }
            let count = adjacencygraph.len();
            
            if (our1_2.0.abs() != true1_2.0.abs()) {
                swap = true;
            }
            if (swap) {
                if (our1_2.1 != true1_2.0) {
                    flipx = true;
                }
                if (our1_2.1 != true1_2.1) {
                    flipy = true;
                } else {
                    if (our1_2.0 != true1_2.0) {
                        flipx = true;
                    }
                    if (our1_2.1 != true1_2.1) {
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
            let finalanswer = (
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

fn ripdiag(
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
