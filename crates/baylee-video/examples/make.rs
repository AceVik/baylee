//! Makes the message somebody would send from a file:
//!
//! ```sh
//! cargo run --release -p baylee-video --example make -- in.mov out 64 [from ms]
//! ```

use std::{error::Error, io::Write, path::Path, time::Instant};

use baylee_video::make::{Order, make};

fn main() -> Result<(), Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, most, rest @ ..] = &words[..] else {
        return Err("in out MiB [from ms]".into());
    };
    let number = |at: usize, or| rest.get(at).map_or(Ok(or), |w| w.parse::<u32>());
    let order = Order {
        from: number(0, 0)?,
        ms: number(1, u32::MAX)?,
        limit: (most.parse::<f64>()? * f64::from(1 << 20)) as usize,
    };
    let (begin, mut started) = (Instant::now(), None);
    let made = make(Path::new(from), order, &mut |part| {
        if part > 0. {
            started.get_or_insert_with(|| begin.elapsed());
        }
        true
    })?;
    writeln!(
        std::io::stdout(),
        "{:?} {}x{} level {}, {} bytes, {:.2?}, the last run from {:.2?}",
        made.codec,
        made.size.wide,
        made.size.high,
        made.level,
        made.file.len(),
        begin.elapsed(),
        started.unwrap_or_default(),
    )?;
    std::fs::write(to, made.file)?;
    Ok(())
}
