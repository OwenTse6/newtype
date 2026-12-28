use std::time::Instant;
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

    let cli = Cli::parse();

    //Store the collection of times that will be used later.
    let mut times = Vec::new();

    //Reuse client.
    let my_client = reqwest::blocking::Client::new();

    for _ in 0..cli.requests {
        //Initiallizing the variables I will use.
        let time_now = Instant::now();
        let req_call = my_client.get(&cli.url).send()?;

        //Get the time and store it. This will be used to print and to get min, max, and average.
        let my_ms = time_now.elapsed().as_millis();

        //Push my time into the collection of times.
        times.push(my_ms);

        println!("{} in {:?} ms",req_call.status(), my_ms);
    }

    //Storing min and max times and printing them.
    let my_min = times.iter().min().unwrap();
    let my_max = times.iter().max().unwrap();

    println!("Min time taken: {:?} ms",my_min);
    println!("Most time taken: {:?} ms",my_max);

    //Calculating the average time and printing it.
    let my_avg = times.iter().sum::<u128>() / times.len() as u128;

    println!("Average time taken: {:?} ms",my_avg);

    Ok(())
}
