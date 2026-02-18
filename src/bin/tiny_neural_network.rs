// Use f32 for performance (SIMD-friendly) rather than f64
const WEIGHTS: [f32; 9] = [
    -1.936, 0.11, -0.18, -2.794, -0.517, -0.597, 2.021, 3.842, -3.776,
];

const SHAPES: [(f32, &str); 4] = [
    (0.125, "straight"),
    (0.375, "square"),
    (0.625, "t_shape"),
    (0.875, "l_shape"),
];

// Inline the sigmoid function for potential compiler optimization
#[inline(always)]
fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}



// Hardcoded 3x3 patterns (flattened)
// 0.0 = black, 1.0 = white
const PATTERN_STRAIGHT: [f32; 9] = [
    0.0, 0.0, 0.0,
    1.0, 1.0, 1.0,
    0.0, 0.0, 0.0,
];

const PATTERN_SQUARE: [f32; 9] = [
    0.0, 0.0, 0.0,
    0.0, 1.0, 1.0,
    0.0, 1.0, 1.0,
];

const PATTERN_T_SHAPE: [f32; 9] = [
    0.0, 0.0, 0.0,
    1.0, 1.0, 1.0,
    0.0, 1.0, 0.0,
];

const PATTERN_L_SHAPE: [f32; 9] = [
    1.0, 0.0, 0.0,
    1.0, 0.0, 0.0,
    1.0, 1.0, 0.0,
];

const PATTERN_SKEW: [f32; 9] = [
    0.0, 0.0, 0.0,
    0.0, 1.0, 1.0,
    1.0, 1.0, 0.0,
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
    println!("Running in-memory pattern tests...");

    let tests = [
        ("Straight", PATTERN_STRAIGHT),
        ("Square", PATTERN_SQUARE),
        ("T-Shape", PATTERN_T_SHAPE),
        ("L-Shape", PATTERN_L_SHAPE),
        ("Skew", PATTERN_SKEW),
    ];

    for (name, pattern) in tests.iter() {
        let (guess, shape) = predict_pattern(pattern);
        println!("Test: {:<10} -> Prediction: {:.4} | Shape: {}", name, guess, shape);
    }
}