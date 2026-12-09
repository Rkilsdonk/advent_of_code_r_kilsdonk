use std::io::Read;

use std::fs::File;

use crate::day_9::MaybeHas::No;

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
            for topcell in &mut matrix[0]{
                topcell.north=MaybeHas::No;
            }
            for row in &mut matrix{
                row.first_mut().unwrap().west=MaybeHas::No;
                row.last_mut().unwrap().east=MaybeHas::No;
            }
            {
            for bottomcell in (matrix.last_mut().unwrap()) {
                bottomcell.south=MaybeHas::No;
            }}
            let mut changed=true;
            while changed {
                changed=false;

            }
        }

        Err(err) => {
            println!("Failed to read day_9: {err}")
        }
    }
}
#[derive(Copy, Clone,PartialEq)] 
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
    fn countyes(&self)->u32 {
        let mut count=0;
        if(self.north==MaybeHas::Yes)
        {
            count+=1;
        }
        if(self.south==MaybeHas::Yes)
        {
            count+=1;
        }
        if(self.east==MaybeHas::Yes)
        {
            count+=1;
        }
        if(self.west==MaybeHas::Yes)
        {
            count+=1;
        }
        return count;
    }
    fn countno(&self)->u32 {
        let mut count=0;
        if(self.north==MaybeHas::No)
        {
            count+=1;
        }
        if(self.south==MaybeHas::No)
        {
            count+=1;
        }
        if(self.east==MaybeHas::No)
        {
            count+=1;
        }
        if(self.west==MaybeHas::No)
        {
            count+=1;
        }
        return count;
    }
}
    
