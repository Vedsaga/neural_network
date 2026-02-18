
use neural_network::{
    sigmoid, PATTERN_L_SHAPE, PATTERN_SKEW, PATTERN_SQUARE, PATTERN_STRAIGHT, PATTERN_T_SHAPE,
    SHAPES,
};

// Use f32 for performance (SIMD-friendly) rather than f64
const WEIGHTS: [f32; 9] = [
    -1.936, 0.11, -0.18, -2.794, -0.517, -0.597, 2.021, 3.842, -3.776,
];

fn predict_pattern(pattern: &[f32; 9]) -> (f32, &'static str) {
    let weighted_sum: f32 = pattern
        .iter()
        .zip(WEIGHTS.iter())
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
    println!("Running Experiment 01: Hardcoded Inference...");

    let tests = [
        ("Straight", PATTERN_STRAIGHT),
        ("Square", PATTERN_SQUARE),
        ("T-Shape", PATTERN_T_SHAPE),
        ("L-Shape", PATTERN_L_SHAPE),
        ("Skew", PATTERN_SKEW),
    ];

    for (name, pattern) in tests.iter() {
        let (guess, shape) = predict_pattern(pattern);
        println!(
            "Test: {:<10} -> Prediction: {:.4} | Shape: {}",
            name, guess, shape
        );
    }
}
