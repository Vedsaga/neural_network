
use plotters::prelude::*;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

fn read_csv(filename: &str) -> Result<Vec<(f32, f32)>, Box<dyn Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut data = Vec::new();

    for (i, line) in reader.lines().enumerate() {
        if i == 0 { continue; } // Skip header
        let line = line?;
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() == 2 {
            let epoch: f32 = parts[0].trim().parse()?;
            let loss: f32 = parts[1].trim().parse()?;
            data.push((epoch, loss));
        }
    }
    Ok(data)
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("Running Experiment 04: Visualizer (Analysis Mode)...");

    let random_file = "results/random_init.csv";
    let zero_file = "results/zero_init.csv";

    // 1. Single Mode (Random Init)
    if Path::new(random_file).exists() {
        println!("Found {}. Generating Single Plot...", random_file);
        let random_data = read_csv(random_file)?;
        neural_network::plot_training_history(
            &[("Random Init", &random_data, &RED)],
            "results/plot_random.png",
        )?;
    } else {
        println!("Warning: {} not found. Run 02_training_random_init first.", random_file);
    }

    // 2. Compare Mode (Random vs Zero)
    if Path::new(random_file).exists() && Path::new(zero_file).exists() {
        println!("Found both files. Generating Comparison Plot...");
        let random_data = read_csv(random_file)?;
        let zero_data = read_csv(zero_file)?;

        neural_network::plot_training_history(
            &[
                ("Random Init", &random_data, &RED),
                ("Zero Init", &zero_data, &BLUE),
            ],
            "results/plot_compare.png",
        )?;
    } else {
        println!("Skipping Comparison Plot (need both CSVs).");
    }

    Ok(())
}
