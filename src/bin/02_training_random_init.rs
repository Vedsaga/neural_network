
use neural_network::{
    sigmoid, PATTERN_L_SHAPE, PATTERN_SKEW, PATTERN_SQUARE, PATTERN_STRAIGHT, PATTERN_T_SHAPE,
    SHAPES,
};

// Initial weights (Seed from user example)
const W_SEED: [f32; 9] = [
    0.08, 0.11, -0.18, 0.17, 0.09, 0.01, -0.12, 0.15, 0.04
];

const EPOCHS: usize = 1000;
const LEARNING_RATE: f32 = 0.1;

use std::fs::File;
use std::io::Write;

fn train(
    patterns: &[[f32; 9]],
    targets: &[f32],
    mut weights: [f32; 9],
    filename: &str,
) -> [f32; 9] {
    println!("Starting Training for {} Epochs...", EPOCHS);
    let mut file = File::create(filename).expect("Unable to create file");
    writeln!(file, "epoch,loss").expect("Unable to write header");

    for epoch in 1..=EPOCHS {
        let mut total_error = 0.0;

        for (i, pattern) in patterns.iter().enumerate() {
            let target = targets[i];

            // Forward pass
            let weighted_sum: f32 = pattern
                .iter()
                .zip(weights.iter())
                .map(|(p, w)| p * w)
                .sum();
            
            let prediction = sigmoid(weighted_sum);
            let error = target - prediction;

            // Update weights: w = w + (lr * error * input)
            for j in 0..9 {
                weights[j] += LEARNING_RATE * error * pattern[j];
            }

            total_error += error.abs();
        }

        writeln!(file, "{},{}", epoch, total_error).expect("Unable to write data");

        if epoch % 100 == 0 || epoch == 1 {
            println!("Epoch: {:<4} | Total Error: {:.4}", epoch, total_error);
        }
    }

    println!("TRAINING COMPLETE! Data saved to {}", filename);
    println!("Final Weights: {:?}", weights);
    weights
}

fn predict_pattern(pattern: &[f32; 9], weights: &[f32; 9]) -> (f32, &'static str) {
    let weighted_sum: f32 = pattern
        .iter()
        .zip(weights.iter())
        .map(|(pixel, &weight)| pixel * weight)
        .sum();

    let guess = sigmoid(weighted_sum);

    let shape = SHAPES
        .iter()
        .find(|(threshold, _)| guess < *threshold)
        .map(|(_, name)| *name)
        .unwrap_or("skew");

    (guess, shape)
}

fn main() {
    println!("Running Experiment 02: Training from Scratch...");

    // Training Data
    let patterns = [
        PATTERN_STRAIGHT,
        PATTERN_SQUARE,
        PATTERN_T_SHAPE,
        PATTERN_L_SHAPE,
        PATTERN_SKEW,
    ];

    // Targets corresponding to the patterns
    // Straight=0.0, Square=0.25, T=0.5, L=0.75, Skew=1.0
    let targets = [0.0, 0.25, 0.5, 0.75, 1.0];

    // Train the network
    let trained_weights = train(&patterns, &targets, W_SEED, "results/random_init.csv");

    println!("\nVerifying with Trained Weights:");
    let tests = [
        ("Straight", PATTERN_STRAIGHT),
        ("Square", PATTERN_SQUARE),
        ("T-Shape", PATTERN_T_SHAPE),
        ("L-Shape", PATTERN_L_SHAPE),
        ("Skew", PATTERN_SKEW),
    ];

    for (name, pattern) in tests.iter() {
        let (guess, shape) = predict_pattern(pattern, &trained_weights);
        println!("Test: {:<10} -> Prediction: {:.4} | Shape: {}", name, guess, shape);
    }
}
