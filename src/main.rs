use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>>{

    //Store the collection of times that will be used later.
    let mut times = Vec::new();

    //Reuse client.
    let my_client = reqwest::blocking::Client::new();

    for _ in 0..20 {
        //Initiallizing the variables I will use.
        let time_now = Instant::now();
        let req_call = reqwest::blocking::get("https://example.com")?;
        //let req_call = my_client.get("https://example.com").send()?;

        //Get the time and store it. This will be used to print and to get min, max, and average.
        let my_ms = time_now.elapsed().as_millis();

        //Push my time into the collection of times.
        times.push(my_ms);

        println!("{} in {:?} ms",req_call.status(), my_ms);
    }

    let my_min = times.iter().min().unwrap();
    let my_max = times.iter().max().unwrap();

    println!("Min time taken: {:?} ms",my_min);
    println!("Most time taken: {:?} ms",my_max);

    let my_avg = times.iter().sum::<u128>() / times.len() as u128;

    println!("Average time taken: {:?} ms",my_avg);

    Ok(())
}
