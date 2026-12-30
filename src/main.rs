use clap::Parser;
use std::time::Duration;
use std::time::Instant;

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut failures = 0;

    let cli = Cli::parse();

    if cli.requests == 0 {
        eprintln!("newtype error: please enter a number higher than 0!");
        return Ok(());
    }

    //Store the collection of times that will be used later.
    let mut times = Vec::new();

    let my_client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()?;

    for _ in 0..cli.requests {
        let time_now = Instant::now();
        let req_call = my_client.get(&cli.url).send();
        let my_ms = time_now.elapsed().as_millis();

        //In case of errors, continue running instead of crashing.
        match req_call {
            //If there is no error, proceed.
            Ok(response) => {
                //Push my time into the collection of times if no error were found.
                times.push(my_ms);
                println!("{} in {:?} ms", response.status(), my_ms);
            }
            //Prints error if present, but will not stop the program.
            Err(err) => {
                failures += 1;
                eprintln!("newtype error: {}.", err);
            }
        }
    }

    println!("Succeeded: {}, Failed: {}", times.len(), failures);

    //In case of a constant error, time will not have anything stored, which causes an error when getting min, max, and avg.
    //This if statement will guard against it.
    if !times.is_empty() {
        let my_min = times.iter().min().unwrap();
        let my_max = times.iter().max().unwrap();
        let my_avg = times.iter().sum::<u128>() / times.len() as u128;

        println!("Min: {:?} ms, Max: {:?}, Average: {:?}", my_min, my_max, my_avg);
    } else {
        println!("No successful results, no stats will be displayed.");
    }

    times.sort();

    let p_50: f64 = 0.5 * times.len() as f64;
    let p_95: f64 = 0.95 * times.len() as f64;

    let p50_rounded = p_50.ceil();
    let p_95_rounded = p_95.ceil();

    println!("p50: {} ms, p95: {} ms",times[p50_rounded as usize - 1], times[p_95_rounded as usize - 1]);

    Ok(())
}