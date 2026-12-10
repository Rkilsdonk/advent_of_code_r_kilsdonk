use std::io::Read;

use std::fs::File;

pub fn day_9(mut input: File) -> () {
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            let lines = buf.lines();
            let mut matrix: Vec<Vec<Cell>> = Vec::new();
            for line in lines {
                let mut cells = Vec::new();
                for char in line.chars() {
                    match char {
                        '#' => {
                            cells.push(Cell {
                                north: MaybeHas::No,
                                south: MaybeHas::No,
                                east: MaybeHas::No,
                                west: MaybeHas::No,
                            });
                        }
                        '|' => {
                            cells.push(Cell {
                                north: MaybeHas::Yes,
                                south: MaybeHas::Yes,
                                east: MaybeHas::No,
                                west: MaybeHas::No,
                            });
                        }
                        '-' => {
                            cells.push(Cell {
                                north: MaybeHas::No,
                                south: MaybeHas::No,
                                east: MaybeHas::Yes,
                                west: MaybeHas::Yes,
                            });
                        }
                        'F' => {
                            cells.push(Cell {
                                north: MaybeHas::No,
                                south: MaybeHas::Yes,
                                east: MaybeHas::Yes,
                                west: MaybeHas::No,
                            });
                        }
                        '7' => {
                            cells.push(Cell {
                                north: MaybeHas::No,
                                south: MaybeHas::Yes,
                                east: MaybeHas::No,
                                west: MaybeHas::Yes,
                            });
                        }
                        'L' => {
                            cells.push(Cell {
                                north: MaybeHas::Yes,
                                south: MaybeHas::No,
                                east: MaybeHas::Yes,
                                west: MaybeHas::No,
                            });
                        }
                        'J' => {
                            cells.push(Cell {
                                north: MaybeHas::Yes,
                                south: MaybeHas::No,
                                east: MaybeHas::No,
                                west: MaybeHas::Yes,
                            });
                        }
                        '.' => {
                            cells.push(Cell {
                                north: MaybeHas::Maybe,
                                south: MaybeHas::Maybe,
                                east: MaybeHas::Maybe,
                                west: MaybeHas::Maybe,
                            });
                        }

                        _ => {
                            println!("Invalid Character");
                            return;
                        }
                    }
                }
                matrix.push(cells);
            }
            for topcell in &mut matrix[0] {
                topcell.north = MaybeHas::No;
            }
            for row in &mut matrix {
                row.first_mut().unwrap().west = MaybeHas::No;
                row.last_mut().unwrap().east = MaybeHas::No;
            }
            {
                for bottomcell in matrix.last_mut().unwrap() {
                    bottomcell.south = MaybeHas::No;
                }
            }
            let mut changed = true;
            while changed {
                changed = false;
                for (yindex) in 0..matrix.len() {
                    for (xindex) in 0..matrix[yindex].len() {
                        if (matrix[yindex][xindex].normalize()) {
                            changed = true;
                        }
                        if matrix[yindex][xindex].north == MaybeHas::Yes {
                            //should swap these to check for overwriting yes with no, but that is annoying
                            if matrix[yindex - 1][xindex].south != MaybeHas::Yes {
                                matrix[yindex - 1][xindex].south = MaybeHas::Yes;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].south == MaybeHas::Yes {
                            if matrix[yindex + 1][xindex].north != MaybeHas::Yes {
                                matrix[yindex + 1][xindex].north = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].east == MaybeHas::Yes {
                            if matrix[yindex][xindex + 1].west != MaybeHas::Yes {
                                matrix[yindex][xindex + 1].west = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].west == MaybeHas::Yes {
                            if matrix[yindex][xindex - 1].east != MaybeHas::Yes {
                                matrix[yindex][xindex - 1].east = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].north == MaybeHas::No && yindex != 0 {
                            //should swap these to check for overwriting yes with no, but that is annoying
                            if matrix[yindex - 1][xindex].south != MaybeHas::No {
                                matrix[yindex - 1][xindex].south = MaybeHas::No;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].south == MaybeHas::No
                            && yindex != matrix.len() - 1
                        {
                            if matrix[yindex + 1][xindex].north != MaybeHas::No {
                                matrix[yindex + 1][xindex].north = MaybeHas::No;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].east == MaybeHas::No
                            && xindex != matrix[yindex].len() - 1
                        {
                            if matrix[yindex][xindex + 1].west != MaybeHas::No {
                                matrix[yindex][xindex + 1].west = MaybeHas::No;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].west == MaybeHas::No && xindex != 0 {
                            if matrix[yindex][xindex - 1].east != MaybeHas::No {
                                matrix[yindex][xindex - 1].east = MaybeHas::No;
                                changed = true;
                            };
                        }
                    }
                }
            }
            let mut printtime = 0;
            for y in 0..matrix.len() {
                for x in 0..matrix[y].len() {
                    match matrix[y][x] {
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::Yes,
                            east: MaybeHas::No,
                            west: MaybeHas::No,
                        } => {
                            print!("|");
                            printtime += 2 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::No,
                            east: MaybeHas::Yes,
                            west: MaybeHas::Yes,
                        } => {
                            print!("-");
                            printtime += 3 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::Yes,
                            east: MaybeHas::Yes,
                            west: MaybeHas::No,
                        } => {
                            print!("F");
                            printtime += 5 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::Yes,
                            east: MaybeHas::No,
                            west: MaybeHas::Yes,
                        } => {
                            print!("7");
                            printtime += 7 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::No,
                            east: MaybeHas::Yes,
                            west: MaybeHas::No,
                        } => {
                            print!("L");
                            printtime += 11 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::No,
                            east: MaybeHas::No,
                            west: MaybeHas::Yes,
                        } => {
                            print!("J");
                            printtime += 13 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::No,
                            east: MaybeHas::No,
                            west: MaybeHas::No,
                        } => {
                            print!("#");
                        }
                        _ => {
                            print!(".");
                        }
                    }
                }
                print!("\n")
            }
            println!("Day_9_1:{printtime}");
            let mut colormap: Vec<Vec<usize>> = Vec::new();
            let mut colorcount = 0;
            for yindex in 0..matrix.len() {
                let mut thisline = Vec::new();
                for _ in 0..matrix[yindex].len() {
                    thisline.push(colorcount);
                    colorcount += 1;
                }
                colormap.push(thisline);
            }
            changed=true;
            while changed {
                changed = false;
                for (yindex) in 0..matrix.len() {
                    for (xindex) in 0..matrix[yindex].len() {
                        if (matrix[yindex][xindex].normalize()) {
                            changed = true;
                        }
                        if matrix[yindex][xindex].north == MaybeHas::Yes {
                            if colormap[yindex - 1][xindex] != colormap[yindex][xindex] {
                                changed=true;
                                colorcount -= 1;
                                let thiscolor = colormap[yindex][xindex];
                                let othercolor = colormap[yindex - 1][xindex];
                                for yindex2 in 0..matrix.len() {
                                    for xindex2 in 0..matrix[yindex2].len() {
                                        if colormap[yindex2][xindex2] == othercolor {
                                            colormap[yindex2][xindex2] = thiscolor;
                                        }
                                    }
                                }
                            }
                            //should swap these to check for overwriting yes with no, but that is annoying
                            if matrix[yindex - 1][xindex].south != MaybeHas::Yes {
                                matrix[yindex - 1][xindex].south = MaybeHas::Yes;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].south == MaybeHas::Yes {
                            if colormap[yindex + 1][xindex] != colormap[yindex][xindex] {
                                changed=true;
                                colorcount -= 1;

                                let thiscolor = colormap[yindex][xindex];
                                let othercolor = colormap[yindex + 1][xindex];
                                for yindex2 in 0..matrix.len() {
                                    for xindex2 in 0..matrix[yindex2].len() {
                                        if colormap[yindex2][xindex2] == othercolor {
                                            colormap[yindex2][xindex2] = thiscolor;
                                        }
                                    }
                                }
                            }
                            if matrix[yindex + 1][xindex].north != MaybeHas::Yes {
                                matrix[yindex + 1][xindex].north = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].east == MaybeHas::Yes {
                            if colormap[yindex][xindex + 1] != colormap[yindex][xindex] {
                                changed=true;
                                colorcount -= 1;
                                let thiscolor = colormap[yindex][xindex];
                                let othercolor = colormap[yindex][xindex + 1];
                                for yindex2 in 0..matrix.len() {
                                    for xindex2 in 0..matrix[yindex2].len() {
                                        if colormap[yindex2][xindex2] == othercolor {
                                            colormap[yindex2][xindex2] = thiscolor;
                                        }
                                    }
                                }
                            }
                            if matrix[yindex][xindex + 1].west != MaybeHas::Yes {
                                matrix[yindex][xindex + 1].west = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].west == MaybeHas::Yes {
                            if colormap[yindex][xindex - 1] != colormap[yindex][xindex] {
                                changed=true;
                                colorcount -= 1;

                                let thiscolor = colormap[yindex][xindex];
                                let othercolor = colormap[yindex][xindex - 1];
                                for yindex2 in 0..matrix.len() {
                                    for xindex2 in 0..matrix[yindex2].len() {
                                        if colormap[yindex2][xindex2] == othercolor {
                                            colormap[yindex2][xindex2] = thiscolor;
                                        }
                                    }
                                }
                            }
                            if matrix[yindex][xindex - 1].east != MaybeHas::Yes {
                                matrix[yindex][xindex - 1].east = MaybeHas::Yes;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].north == MaybeHas::No && yindex != 0 {
                            //should swap these to check for overwriting yes with no, but that is annoying
                            if matrix[yindex - 1][xindex].south != MaybeHas::No {
                                matrix[yindex - 1][xindex].south = MaybeHas::No;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].south == MaybeHas::No
                            && yindex != matrix.len() - 1
                        {
                            if matrix[yindex + 1][xindex].north != MaybeHas::No {
                                matrix[yindex + 1][xindex].north = MaybeHas::No;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].east == MaybeHas::No
                            && xindex != matrix[yindex].len() - 1
                        {
                            if matrix[yindex][xindex + 1].west != MaybeHas::No {
                                matrix[yindex][xindex + 1].west = MaybeHas::No;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].west == MaybeHas::No
                            && xindex != 0
                        {
                            if matrix[yindex][xindex - 1].east != MaybeHas::No {
                                matrix[yindex][xindex - 1].east = MaybeHas::No;
                                changed = true;
                            };
                        }
                        if matrix[yindex][xindex].north == MaybeHas::Maybe && yindex != 0 {
                            if colormap[yindex - 1][xindex] == colormap[yindex][xindex]
                                && colorcount != 1
                            {
                                matrix[yindex][xindex].north = MaybeHas::No;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].south == MaybeHas::Maybe
                            && yindex != matrix.len() - 1
                        {
                            if colormap[yindex + 1][xindex] == colormap[yindex][xindex]
                                && colorcount != 1
                            {
                                matrix[yindex][xindex].south = MaybeHas::No;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].east == MaybeHas::Maybe
                            && xindex != matrix[yindex].len() - 1
                        {
                            if colormap[yindex][xindex + 1] == colormap[yindex][xindex]
                                && colorcount != 1
                            {
                                matrix[yindex][xindex].east = MaybeHas::No;
                                changed = true;
                            }
                        }
                        if matrix[yindex][xindex].west == MaybeHas::Maybe && xindex != 0 {
                            if colormap[yindex][xindex - 1] == colormap[yindex][xindex]
                                && colorcount != 1
                            {
                                matrix[yindex][xindex].west = MaybeHas::No;
                                changed = true;
                            }
                        }
                    }
                }
            }
            let mut printtime = 0;
            for y in 0..matrix.len() {
                for x in 0..matrix[y].len() {
                    match matrix[y][x] {
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::Yes,
                            east: MaybeHas::No,
                            west: MaybeHas::No,
                        } => {
                            print!("|");
                            printtime += 2 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::No,
                            east: MaybeHas::Yes,
                            west: MaybeHas::Yes,
                        } => {
                            print!("-");
                            printtime += 3 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::Yes,
                            east: MaybeHas::Yes,
                            west: MaybeHas::No,
                        } => {
                            print!("F");
                            printtime += 5 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::Yes,
                            east: MaybeHas::No,
                            west: MaybeHas::Yes,
                        } => {
                            print!("7");
                            printtime += 7 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::No,
                            east: MaybeHas::Yes,
                            west: MaybeHas::No,
                        } => {
                            print!("L");
                            printtime += 11 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::Yes,
                            south: MaybeHas::No,
                            east: MaybeHas::No,
                            west: MaybeHas::Yes,
                        } => {
                            print!("J");
                            printtime += 13 * (1 + y + 1000 * x)
                        }
                        Cell {
                            north: MaybeHas::No,
                            south: MaybeHas::No,
                            east: MaybeHas::No,
                            west: MaybeHas::No,
                        } => {
                            print!("#");
                        }
                        _ => {
                            print!(".");
                        }
                    }
                }
                print!("\n")
            }
            println!("Day_9_2:{printtime}")
        }

        Err(err) => {
            println!("Failed to read day_9: {err}")
        }
    }
}
#[derive(Copy, Clone, PartialEq)]
enum MaybeHas {
    Yes,
    No,
    Maybe,
}
#[derive(Copy, Clone)]
struct Cell {
    north: MaybeHas,
    south: MaybeHas,
    east: MaybeHas,
    west: MaybeHas,
}
impl Cell {
    fn countyes(&self) -> u32 {
        let mut count = 0;
        if self.north == MaybeHas::Yes {
            count += 1;
        }
        if self.south == MaybeHas::Yes {
            count += 1;
        }
        if self.east == MaybeHas::Yes {
            count += 1;
        }
        if self.west == MaybeHas::Yes {
            count += 1;
        }
        return count;
    }
    fn countno(&self) -> u32 {
        let mut count = 0;
        if self.north == MaybeHas::No {
            count += 1;
        }
        if self.south == MaybeHas::No {
            count += 1;
        }
        if self.east == MaybeHas::No {
            count += 1;
        }
        if self.west == MaybeHas::No {
            count += 1;
        }
        return count;
    }
    //Returns true if action taken, returns false otherw
    fn normalize(&mut self) -> bool {
        let mut flag = false;
        if self.countyes() == 2 {
            if self.north == MaybeHas::Maybe {
                self.north = MaybeHas::No;
                flag = true;
            }
            if self.south == MaybeHas::Maybe {
                self.south = MaybeHas::No;
                flag = true;
            }
            if self.east == MaybeHas::Maybe {
                self.east = MaybeHas::No;
                flag = true;
            }
            if self.west == MaybeHas::Maybe {
                self.west = MaybeHas::No;
                flag = true;
            }
        } else if self.countno() == 2 {
            if self.north == MaybeHas::Maybe {
                self.north = MaybeHas::Yes;
                flag = true;
            }
            if self.south == MaybeHas::Maybe {
                self.south = MaybeHas::Yes;
                flag = true;
            }
            if self.east == MaybeHas::Maybe {
                self.east = MaybeHas::Yes;
                flag = true;
            }
            if self.west == MaybeHas::Maybe {
                self.west = MaybeHas::Yes;
                flag = true;
            }
        }
        return flag;
    }
}
