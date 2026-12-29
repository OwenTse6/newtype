use std::time::Instant;
use std::time::Duration;
use clap::Parser;

///newtype: an HTTP latency benchmarking tool built with rust.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {

    ///Url link to desired website.
    url: String,

    ///Number of requests to be made.
    #[arg(short = 'n', long, default_value_t = 20)]
    requests: usize,

}

fn main() -> Result<(), Box<dyn std::error::Error>>{

    //Failure counter incase of any potential failures.
    let mut failures = 0;

    let cli = Cli::parse();

    if cli.requests <= 0 {
        println!("newtype error: please enter a number higher than 0!");
        return Ok(());
    }

    //Store the collection of times that will be used later.
    let mut times = Vec::new();

    let my_client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    for _ in 0..cli.requests {
        //Initiallizing the variables I will use.
        let time_now = Instant::now();
        let req_call = my_client.get(&cli.url).send();

        //Get the time and store it. This will be used to print and to get min, max, and average.
        let my_ms = time_now.elapsed().as_millis();
        
        //In case of errors, continue running instead of crashing.
        match req_call {
            //If there is no error, proceed.
            Ok(response) => {
                //Push my time into the collection of times if no error were found.
                times.push(my_ms);
                println!("{} in {:?} ms",response.status(), my_ms);
            }
            //Prints error if present, but will not stop the program.
            Err(err) => { 
                failures += 1;
                println!("newtype error: {}.", err);
            }
        }  
    }

    println!("Succeeded: {}, Failed: {}", times.len(), failures);

    //In case of a constant error, time will not have anything stored, which causes an error when getting min, max, and avg.
    //This if statement will guard against it.
    if !times.is_empty() {
    let my_min = times.iter().min().unwrap();
    let my_max = times.iter().max().unwrap();

    println!("Min time taken: {:?} ms",my_min);
    println!("Most time taken: {:?} ms",my_max);
    let my_avg = times.iter().sum::<u128>() / times.len() as u128;

    println!("Average time taken: {:?} ms",my_avg);
    }
    else {

        println!("No successful results, no stats will be displayed.");

    }

    Ok(())
}