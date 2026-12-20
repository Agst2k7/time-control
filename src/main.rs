use std::time::Instant;
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{Local, Datelike, Timelike};
use std::fs;

fn init_dir_files(){

}

struct Time {
        minute: i32,
        hour: i32,
        day: i32,
        month: i32,
        year: i32,
}

fn time_now() -> Time{
    // returns (hour, minute, day, month, year)
    let elapsed: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let today = chrono::DateTime::from_timestamp(elapsed as i64, 0)
    .unwrap()
    .with_timezone(&Local);
    
    return Time {
        minute: today.minute() as i32,
        hour: today.hour() as i32,
        day: today.day() as i32,
        month: today.month() as i32,
        year: today.year() as i32,
    }
}


fn main(){
    //let start = Instant::now();
    //let mut elapsed = start.elapsed().as_secs();
    
    let time_now: Time = time_now();

    println!("Data: {}:{} {}/{}/{}", time_now.hour, time_now.minute, time_now.day, time_now.month, time_now.year);
    
    

    /*loop{
        elapsed = start.elapsed().as_secs();
        std::thread::sleep(std::time::Duration::from_secs(1));
    }*/
}
