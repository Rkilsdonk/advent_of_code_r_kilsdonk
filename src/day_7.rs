use std::collections::BTreeMap;
use std::io::Read;

use std::fs::File;
pub fn day_7(mut input: File) -> () {
    //ids are just 3 digits, so using map patterns is totally workable
    //file is small enough to read as a string
    let mut buf = String::new();
    let result = input.read_to_string(&mut buf);
    match result {
        Ok(_) => {
            // let lines=buf.lines();
            // let mut finalized:BTreeMap<String,(i32,i32)>=BTreeMap::new();
            // let mut offsets:BTreeMap<String,(String,i32,i32)>=BTreeMap::new();
            // let mut between:BTreeMap<String,(String,String)>=BTreeMap::new();
            // for line in lines{
            //     let mut splitline=line.split(" is ");
            //     let id=splitline.nth(0);
            //     let value=splitline.nth(0);
            //     match (id,value){
            //         (Some(id),Some(value))=>{
            //             let strid=id.to_string();
            //             let strvalue=value.to_string();
            //             if(strvalue.starts_with("at ")){
            //                 let mut strshortened=strvalue.trim_prefix("at ").split(",").map(|coord|{
            //                     coord.parse::<i32>().unwrap()
            //                 });
            //                 let tuple:(i32,i32)=(strshortened.nth(0).unwrap(),strshortened.nth(0).unwrap());
            //                 finalized.insert(strid, tuple);
            //             }else if(strvalue.starts_with("between ")){
            //                 let mut strshortened=strvalue.trim_prefix("between ").split(" and ");
            //                 let tuple=(strshortened.nth(0).unwrap().to_string(),strshortened.nth(0).unwrap().to_string());
            //                 between.insert(strid, tuple);
            //             } else{
            //                 let mut strshortened=strvalue.split(" from ");
            //                 let mut firstpart: std::iter::Map<std::str::Split<'_, &str>, _>=strshortened.nth(0).unwrap().split(",").map(
            //                     |coord|{coord.parse::<i32>().unwrap()}
            //                 );                            
            //                 let name: String=strshortened.nth(0).unwrap().to_string();
            //                 let tuple:(String, i32, i32)=(name,firstpart.nth(0).unwrap(),firstpart.nth(0).unwrap());
            //                 offsets.insert(strid, tuple);
            //             }
            //         }
            //         _=>{println!("Invalid format day_7")}
            //     }

            // }
            // while !finalized.contains_key("SHOVEL") {
            //     for offset in offsets.clone().iter(){
            //         if finalized.contains_key(&offset.1.0){
            //             let base=finalized.get(&offset.1.0).unwrap();
            //             finalized.insert(offset.0.clone(), (offset.1.1+base.0,offset.1.2+base.1));
            //             offsets.remove(offset.0);
            //         }
            //     }
            //     for betweenval in between.clone().iter(){
            //         if finalized.contains_key(&betweenval.1.0)&&finalized.contains_key(&betweenval.1.1){
            //             let base1=finalized.get(&betweenval.1.0).unwrap();
            //             let base2=finalized.get(&betweenval.1.1).unwrap();
            //             finalized.insert(betweenval.0.clone(), ((base1.0+base2.0)/2,(base1.1+base2.1)/2));
            //         }
            //     }
            // }
            // let finalloc: &(i32, i32)=finalized.get("SHOVEL").unwrap();
            // println!("SHOVEL at {finalloc:?}");
            // let mut lastlen=0;
            // while !finalized.contains_key("X") && finalized.len()!=lastlen{
            //     lastlen=finalized.len();
            //     for offset in offsets.clone().iter(){
            //         if finalized.contains_key(&offset.1.0){
            //             let base=finalized.get(&offset.1.0).unwrap();
            //             finalized.insert(offset.0.clone(), (offset.1.1+base.0,offset.1.2+base.1));
            //             offsets.remove(offset.0);
            //         }
            //         if finalized.contains_key(offset.0){
            //             let base=finalized.get(offset.0).unwrap();
            //             finalized.insert(offset.0.clone(), (-1*offset.1.1+base.0,-1*offset.1.2+base.1));
            //             offsets.remove(offset.0);
            //         }
            //     }
            //     for betweenval in between.clone().iter(){
            //         if finalized.contains_key(&betweenval.1.0)&&finalized.contains_key(&betweenval.1.1){
            //             let base1=finalized.get(&betweenval.1.0).unwrap();
            //             let base2=finalized.get(&betweenval.1.1).unwrap();
            //             finalized.insert(betweenval.0.clone(), ((base1.0+base2.0)/2,(base1.1+base2.1)/2));
            //             between.remove(betweenval.0);
            //         } else if finalized.contains_key(&betweenval.1.0) && finalized.contains_key(betweenval.0) {
            //             let base1=finalized.get(&betweenval.1.0).unwrap();
            //             let base2=finalized.get(betweenval.0).unwrap();
            //             finalized.insert(betweenval.1.1.clone(), 
            //             ((base1.0+2*(base1.0-base2.0)),(base1.1+2*(base1.0-base2.0)))
            //         );
            //         }else if finalized.contains_key(&betweenval.1.1) && finalized.contains_key(betweenval.0) {
            //             let base1=finalized.get(&betweenval.1.1).unwrap();
            //             let base2=finalized.get(betweenval.0).unwrap();
            //             finalized.insert(betweenval.1.0.clone(), 
            //             ((base1.0+2*(base1.0-base2.0)),(base1.1+2*(base1.0-base2.0)))
            //         );
            //         }
            //     }
            // }
            // if(finalized.len()!=lastlen){
            // let finalloc: &(i32, i32)=finalized.get("X").unwrap();
            // println!("X at {finalloc:?}")}
            // else{
            //     println!("Stalled:{lastlen}")
            // }

        } 
        

        Err(err) => {
            println!("Failed to read day_1_1: {err}")
        }
    }
}
