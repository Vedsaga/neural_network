
// Re-export constants for easy access
pub const SHAPES: [(f32, &str); 4] = [
    (0.125, "straight"),
    (0.375, "square"),
    (0.625, "t_shape"),
    (0.875, "l_shape"),
];

// Hardcoded 3x3 patterns (flattened)
// 0.0 = black, 1.0 = white
pub const PATTERN_STRAIGHT: [f32; 9] = [
    0.0, 0.0, 0.0,
    1.0, 1.0, 1.0,
    0.0, 0.0, 0.0,
];

pub const PATTERN_SQUARE: [f32; 9] = [
    0.0, 0.0, 0.0,
    0.0, 1.0, 1.0,
    0.0, 1.0, 1.0,
];

pub const PATTERN_T_SHAPE: [f32; 9] = [
    0.0, 0.0, 0.0,
    1.0, 1.0, 1.0,
    0.0, 1.0, 0.0,
];

pub const PATTERN_L_SHAPE: [f32; 9] = [
    1.0, 0.0, 0.0,
    1.0, 0.0, 0.0,
    1.0, 1.0, 0.0,
];

pub const PATTERN_SKEW: [f32; 9] = [
    0.0, 0.0, 0.0,
    0.0, 1.0, 1.0,
    1.0, 1.0, 0.0,
];
