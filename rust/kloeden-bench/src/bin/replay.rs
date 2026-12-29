//! Emit exact terminal bits for common-input cross-language replay.
use kloeden_bench::{
    load,
    schemes::{run_euler, run_milstein, run_taylor15},
};
use std::io::{self, Write};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = load(std::env::args_os().nth(1).ok_or("fixture dir")?)?;
    let m = &fixture.meta;
    let mut result = vec![0.0; m.n_paths as usize];
    let mut out = io::BufWriter::new(io::stdout().lock());
    for run in [run_euler, run_milstein, run_taylor15] {
        run(
            fixture.dw(),
            m.x0,
            m.dt,
            m.n_paths as usize,
            m.n_steps as usize,
            0.05,
            0.2,
            &mut result,
        );
        for value in &result {
            if !value.is_finite() {
                return Err("nonfinite terminal".into());
            }
            out.write_all(&value.to_le_bytes())?;
        }
    }
    Ok(())
}
