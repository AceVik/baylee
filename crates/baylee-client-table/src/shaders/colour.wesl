// What a colour written down for a screen is in the light the target adds up.

const LINEAR_1: f32 = 0.066434;
const LINEAR_2: f32 = 0.194995;
const LINEAR_3: f32 = 1.769194;
const LINEAR_4: f32 = -1.777575;
const LINEAR_5: f32 = 0.750735;

/// sRGB to linear, componentwise, for the colours a shader is written with.
///
/// A polynomial through the curve and its straight foot, less than half of
/// one of a screen's 256 levels off anywhere (`feltmat::pattern_tests`): a
/// phone works out a power in the slowest unit it has, and every pixel of
/// the table asks for three.
fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return c * (LINEAR_1 + c * (LINEAR_2 + c * (LINEAR_3 + c * (LINEAR_4 + c * LINEAR_5))));
}
