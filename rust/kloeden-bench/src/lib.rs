//! Checked, owned Brownian-increment fixtures. Timed kernels use one immutable
//! decoded buffer, never a mutable file-backed mapping.
pub mod schemes;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{self, Read},
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Deserialize)]
pub struct Meta {
    pub seed: u64,
    pub n_paths: u64,
    pub n_steps: u64,
    pub dt: f64,
    pub t: f64,
    pub x0: f64,
    pub rng_family: String,
    pub sha256: String,
}

pub struct Fixture {
    pub meta: Meta,
    dw: Vec<f64>,
}

impl Fixture {
    pub fn dw(&self) -> &[f64] {
        &self.dw
    }
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    #[error("meta parse: {0}")]
    Toml(#[from] toml::de::Error),
    #[error("sha256 mismatch: bin={0}, meta={1}")]
    Sha256Mismatch(String, String),
    #[error("size mismatch: bin={bin_len}, expected n_paths*n_steps*8={expected}")]
    SizeMismatch { bin_len: usize, expected: usize },
    #[error("invalid fixture: {0}")]
    Invalid(&'static str),
}

fn expected_bytes(meta: &Meta) -> Result<usize, LoadError> {
    if meta.n_paths < 2 || meta.n_steps == 0 {
        return Err(LoadError::Invalid("need at least two paths and one step"));
    }
    if ![meta.dt, meta.t, meta.x0]
        .iter()
        .all(|v| v.is_finite() && *v > 0.0)
    {
        return Err(LoadError::Invalid("nonpositive or nonfinite dt, t, x0"));
    }
    let covered = meta.dt * meta.n_steps as f64;
    if !covered.is_finite() || (covered - meta.t).abs() > 8.0 * f64::EPSILON * meta.t {
        return Err(LoadError::Invalid("inconsistent horizon"));
    }
    fixture_extent(meta.n_paths, meta.n_steps)
        .ok_or(LoadError::Invalid("fixture byte extent overflows"))
}

/// Byte extent for an admissible path/step shape; finite allocation resources
/// are a separate check performed by the loader/generator.
pub fn fixture_extent(n_paths: u64, n_steps: u64) -> Option<usize> {
    if n_paths < 2 || n_steps == 0 {
        return None;
    }
    n_paths
        .checked_mul(n_steps)
        .and_then(|n| n.checked_mul(8))
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n <= isize::MAX as usize)
}

pub fn load(dir: impl AsRef<Path>) -> Result<Fixture, LoadError> {
    let dir = dir.as_ref();
    let meta: Meta = toml::from_str(&std::fs::read_to_string(
        dir.join("brownian_increments.meta"),
    )?)?;
    let expected = expected_bytes(&meta)?;
    let mut file = std::fs::File::open(dir.join("brownian_increments.bin"))?;
    let actual = file.metadata()?.len();
    if actual != expected as u64 {
        return Err(LoadError::SizeMismatch {
            bin_len: usize::try_from(actual).unwrap_or(usize::MAX),
            expected,
        });
    }
    let mut bin = Vec::new();
    bin.try_reserve_exact(expected)
        .map_err(|_| LoadError::Invalid("cannot allocate fixture"))?;
    file.by_ref()
        .take(expected as u64 + 1)
        .read_to_end(&mut bin)?;
    if bin.len() != expected {
        return Err(LoadError::SizeMismatch {
            bin_len: bin.len(),
            expected,
        });
    }
    let computed = format!("{:x}", Sha256::digest(&bin));
    if computed != meta.sha256 {
        return Err(LoadError::Sha256Mismatch(computed, meta.sha256.clone()));
    }
    let mut dw = Vec::new();
    dw.try_reserve_exact(expected / 8)
        .map_err(|_| LoadError::Invalid("cannot allocate decoded fixture"))?;
    for bytes in bin.chunks_exact(8) {
        let value = f64::from_le_bytes(bytes.try_into().expect("eight bytes"));
        if !value.is_finite() {
            return Err(LoadError::Invalid("nonfinite increment"));
        }
        dw.push(value);
    }
    Ok(Fixture { meta, dw })
}

pub fn default_fixtures_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("KLOEDEN_FIXTURES_DIR") {
        return dir.into();
    }
    let manifest = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest)
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("fixtures")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_extent_and_time_errors() {
        let mut meta = Meta {
            seed: 1,
            n_paths: 2,
            n_steps: 4,
            dt: 0.25,
            t: 1.0,
            x0: 100.0,
            rng_family: "test".into(),
            sha256: String::new(),
        };
        assert_eq!(expected_bytes(&meta).unwrap(), 64);
        meta.n_paths = u64::MAX;
        assert!(expected_bytes(&meta).is_err());
        meta.n_paths = 2;
        meta.dt = 0.2;
        assert!(expected_bytes(&meta).is_err());
        meta.dt = f64::NAN;
        assert!(expected_bytes(&meta).is_err());
    }
    #[test]
    fn fixture_loads_and_matches_meta() {
        let dir = default_fixtures_dir();
        let f = load(&dir).expect("generate fixture with scripts/gen-fixtures.sh");
        assert_eq!(f.dw().len() as u64, f.meta.n_paths * f.meta.n_steps);
        assert!(f.dw().iter().all(|x| x.is_finite()));
    }
}
