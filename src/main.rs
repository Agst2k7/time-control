use std::time::Instant;
use std::time::{SystemTime, UNIX_EPOCH};
use chrono::{Local, Datelike, Timelike};

fn time_now() -> (i32, i32, i32, i32, i32){
    // returns (hour, minute, day, month, year)
    let elapsed: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let today = chrono::DateTime::from_timestamp(elapsed as i64, 0)
    .unwrap()
    .with_timezone(&Local);

    return (today.hour() as i32, today.minute() as i32, today.day() as i32, today.month() as i32, today.year() as i32);
}


fn main() {
    let start = Instant::now();
    //let mut elapsed = start.elapsed().as_secs();
    
    let time_now: (i32, i32, i32, i32, i32) = time_now();

    println!("Data: {}:{} {}/{}/{}", time_now.0, time_now.1, time_now.2, time_now.3, time_now.4);
    
    

    /*loop{
        elapsed = start.elapsed().as_secs();
        std::thread::sleep(std::time::Duration::from_secs(1));
    }*/
}
