//! Writes `models/dfn3.bin` from the three ONNX files of `DeepFilterNet3`.
//!
//! ```text
//! cargo run -p baylee-voice --example pack_dfn3 -- <folder with enc.onnx, erb_dec.onnx, df_dec.onnx> <file>
//! ```
//!
//! ONNX is protocol buffers: a length-delimited tree of numbered fields. The
//! few fields that hold names and numbers are read here directly, the rest is
//! passed over. The network's shape is known (`src/denoise/net.rs`), so what
//! counts is only where each tensor goes and in which order its axes lie.

use std::collections::HashMap;
use std::path::Path;
use std::{env, fs, process};

/// The fields of one protocol buffer message: its number, and its bytes or
/// its plain value.
fn fields(mut bytes: &[u8]) -> Vec<(u64, &[u8], u64)> {
    fn varint(bytes: &mut &[u8]) -> u64 {
        let mut value = 0;
        for shift in (0..64).step_by(7) {
            let byte = bytes[0];
            *bytes = &bytes[1..];
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                break;
            }
        }
        value
    }
    let mut found = Vec::new();
    while !bytes.is_empty() {
        let key = varint(&mut bytes);
        let (body, value): (&[u8], u64) = match key & 7 {
            0 => (&[], varint(&mut bytes)),
            kind @ (1 | 5) => {
                let (body, rest) = bytes.split_at(if kind == 1 { 8 } else { 4 });
                bytes = rest;
                (body, 0)
            }
            2 => {
                let length = varint(&mut bytes) as usize;
                let (body, rest) = bytes.split_at(length);
                bytes = rest;
                (body, 0)
            }
            kind => panic!("unknown wire kind {kind}"),
        };
        found.push((key >> 3, body, value));
    }
    found
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A tensor's name and its numbers (`TensorProto`: 8 name, 9 raw data, 4 floats).
fn tensor(bytes: &[u8]) -> (String, Vec<f32>) {
    let (mut name, mut numbers) = (String::new(), Vec::new());
    for (field, body, _) in fields(bytes) {
        match field {
            8 => name = text(body),
            4 | 9 => {
                let (fours, _) = body.as_chunks::<4>();
                numbers.extend(fours.iter().map(|four| f32::from_le_bytes(*four)));
            }
            _ => {}
        }
    }
    (name, numbers)
}

/// The named numbers of one file: initializers, and constants by the name of
/// the node's output.
struct Model(HashMap<String, Vec<f32>>);

impl Model {
    fn read(path: &Path) -> Self {
        let bytes = fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let mut tensors = HashMap::new();
        for (_, graph, _) in fields(&bytes).into_iter().filter(|(field, ..)| *field == 7) {
            for (field, body, _) in fields(graph) {
                match field {
                    5 => {
                        let (name, numbers) = tensor(body);
                        tensors.insert(name, numbers);
                    }
                    1 => {
                        let node = fields(body);
                        let output = node.iter().find(|(field, ..)| *field == 2);
                        let attribute = node.iter().find(|(field, ..)| *field == 5);
                        let (Some(output), Some(attribute)) = (output, attribute) else {
                            continue;
                        };
                        if let Some((_, value, _)) = fields(attribute.1)
                            .into_iter()
                            .find(|(field, ..)| *field == 5)
                        {
                            tensors.insert(text(output.1), tensor(value).1);
                        }
                    }
                    _ => {}
                }
            }
        }
        Self(tensors)
    }

    fn get(&self, name: &str, count: usize) -> &[f32] {
        let numbers = self
            .0
            .get(name)
            .unwrap_or_else(|| panic!("no tensor {name}"));
        assert_eq!(numbers.len(), count, "{name}");
        numbers
    }
}

/// What goes into the file, in order.
struct Packed(Vec<u8>);

impl Packed {
    /// `outer * inner` numbers whose axes change places.
    fn turned(&mut self, numbers: &[f32], outer: usize) {
        let inner = numbers.len() / outer;
        for column in 0..inner {
            for row in 0..outer {
                self.one(numbers[row * inner + column]);
            }
        }
    }

    fn plain(&mut self, numbers: &[f32]) {
        for number in numbers {
            self.one(*number);
        }
    }

    fn one(&mut self, number: f32) {
        self.0.extend(half(number).to_le_bytes());
    }

    /// 64 rows of 256 numbers as bytes: every row's scale, then four columns
    /// at a time, row by row (`src/denoise/small.rs`).
    fn panel(&mut self, numbers: &[f32]) {
        let (rows, _) = numbers.as_chunks::<256>();
        let scales: Vec<f32> = rows
            .iter()
            .map(|row| {
                let most = row.iter().fold(0f32, |most, number| most.max(number.abs()));
                // The scale as the reader will have it, and never too small
                // for the largest number.
                let bits = half(most / 127.0);
                self.0.extend(bits.to_le_bytes());
                f32::from_bits(u32::from(bits) << 13) * f32::from_bits((127 + 112) << 23)
            })
            .collect();
        for group in 0..64 {
            for (row, scale) in rows.iter().zip(&scales) {
                for number in &row[group * 4..][..4] {
                    self.0
                        .push((number / scale).round().clamp(-127.0, 127.0) as i8 as u8);
                }
            }
        }
    }

    /// Depthwise taps, the matrix behind them column by column, the bias.
    fn separable(&mut self, model: &Model, taps: &str, matrix: u32, bias: u32) {
        self.turned(model.get(taps, 64 * 3), 64);
        self.matrix(model, matrix, bias);
    }

    fn matrix(&mut self, model: &Model, matrix: u32, bias: u32) {
        self.turned(model.get(&format!("onnx::Conv_{matrix}"), 64 * 64), 64);
        self.plain(model.get(&format!("onnx::Conv_{bias}"), 64));
    }

    fn gru(&mut self, model: &Model, [input, state, bias]: [&str; 3]) {
        for matrix in [input, state] {
            for panel in model.get(matrix, 768 * 256).chunks(64 * 256) {
                self.panel(panel);
            }
        }
        // The gates' biases of input and state belong together, except the
        // candidate's: the reset gate stands between its two.
        let (input, state) = model.get(bias, 1536).split_at(768);
        for gate in 0..2 {
            let at = gate * 256..(gate + 1) * 256;
            for (input, state) in input[at.clone()].iter().zip(&state[at]) {
                self.one(input + state);
            }
        }
        self.plain(&input[512..]);
        self.plain(&state[512..]);
    }
}

fn main() {
    let mut arguments = env::args_os().skip(1);
    let (Some(folder), Some(file)) = (arguments.next(), arguments.next()) else {
        eprintln!("pack_dfn3 <folder with the three ONNX files> <file to write>");
        process::exit(2);
    };
    let [enc, gain, filter] = ["enc", "erb_dec", "df_dec"]
        .map(|name| Model::read(&Path::new(&folder).join(name).with_extension("onnx")));
    let mut packed = Packed(Vec::new());

    packed.turned(enc.get("onnx::Conv_282", 64 * 9), 64);
    packed.plain(enc.get("onnx::Conv_283", 64));
    packed.separable(&enc, "erb_conv1.0.weight", 285, 286);
    packed.separable(&enc, "erb_conv2.0.weight", 288, 289);
    packed.separable(&enc, "erb_conv3.0.weight", 291, 292);
    packed.turned(enc.get("df_conv0.1.weight", 64 * 9), 64);
    packed.matrix(&enc, 294, 295);
    packed.separable(&enc, "df_conv1.0.weight", 297, 298);
    packed.plain(enc.get("df_fc_emb.0.weight", 32 * 96 * 16));
    packed.plain(enc.get("emb_gru.linear_in.0.weight", 16 * 32 * 16));
    let constants = |of: [u32; 3]| of.map(|number| format!("/emb_gru/Constant_{number}_output_0"));
    packed.gru(&enc, constants([3, 4, 5]).each_ref().map(String::as_str));
    packed.plain(enc.get("emb_gru.linear_out.0.weight", 16 * 16 * 32));
    packed.plain(enc.get("onnx::MatMul_337", 512));
    packed.plain(enc.get("lsnr_fc.0.bias", 1));

    packed.plain(gain.get("emb_gru.linear_in.0.weight", 16 * 32 * 16));
    packed.gru(&gain, constants([3, 4, 5]).each_ref().map(String::as_str));
    packed.gru(&gain, constants([9, 10, 11]).each_ref().map(String::as_str));
    packed.plain(gain.get("emb_gru.linear_out.0.weight", 16 * 16 * 32));
    for (skip, taps, matrix) in [
        (288, "convt3", 291),
        (294, "convt2", 297),
        (300, "convt1", 303),
    ] {
        packed.plain(gain.get(&format!("onnx::Conv_{skip}"), 64));
        packed.plain(gain.get(&format!("onnx::Conv_{}", skip + 1), 64));
        packed.separable(&gain, &format!("{taps}.0.weight"), matrix, matrix + 1);
    }
    packed.plain(gain.get("onnx::Conv_306", 64));
    packed.plain(gain.get("onnx::Conv_307", 64));
    packed.turned(gain.get("onnx::Conv_309", 64 * 3), 64);
    packed.plain(gain.get("onnx::Conv_310", 1));

    packed.plain(filter.get("df_gru.linear_in.0.weight", 8 * 64 * 32));
    packed.gru(&filter, ["onnx::GRU_291", "onnx::GRU_292", "onnx::GRU_293"]);
    packed.gru(&filter, ["onnx::GRU_311", "onnx::GRU_312", "onnx::GRU_313"]);
    packed.plain(filter.get("df_skip.weight", 16 * 32 * 16));
    for answer in filter.get("df_convp.1.weight", 10 * 32 * 5).chunks(32 * 5) {
        packed.turned(answer, 32);
    }
    packed.turned(filter.get("onnx::Conv_268", 100), 10);
    packed.plain(filter.get("onnx::Conv_269", 10));
    packed.plain(filter.get("df_out.0.weight", 16 * 16 * 60));

    fs::write(&file, packed.0).expect("the file can be written");
}

/// The nearest half-precision number, ties to even.
fn half(number: f32) -> u16 {
    let sign = ((number.to_bits() >> 16) & 0x8000) as u16;
    let magnitude = number.abs();
    assert!(magnitude < 65_504.0, "{number} does not fit");
    // Below the smallest normal half the step is fixed, above it goes with the
    // exponent; adding a number 2^13 steps up rounds to the step.
    let exponent = (magnitude.to_bits() >> 23).max(127 - 14);
    let base = f32::from_bits((exponent + 13) << 23);
    let rounded = (magnitude + base) - base;
    let scaled = rounded * f32::from_bits((127 - 112) << 23);
    sign | (scaled.to_bits() >> 13) as u16
}
