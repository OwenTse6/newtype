use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>>{

    //Initiallizing the variables I will use.
    let time_now = Instant::now();
    let req_call = reqwest::blocking::get("https://parkzer.com/")?;

    println!("{:?} in {:?} ms",req_call.status(), time_now.elapsed().as_millis());

    Ok(())
}
