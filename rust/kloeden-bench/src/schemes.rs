//! Matched strict scalar kernels used by both benchmarks and conformance replay.
#[inline(always)]
fn euler_step(x: f64, mu: f64, sigma: f64, dt: f64, dw: f64) -> f64 {
    x + (mu * x * dt + sigma * x * dw)
}

pub fn run_euler(
    dw: &[f64],
    x0: f64,
    dt: f64,
    n_paths: usize,
    n_steps: usize,
    mu: f64,
    sigma: f64,
    terminal: &mut [f64],
) {
    for i in 0..n_paths {
        let mut x = x0;
        let row = &dw[i * n_steps..(i + 1) * n_steps];
        for s in 0..n_steps {
            x = euler_step(x, mu, sigma, dt, row[s]);
        }
        terminal[i] = x;
    }
}

#[inline(always)]
fn milstein_step(x: f64, mu: f64, sigma: f64, half_sigma_sq: f64, dt: f64, dw: f64) -> f64 {
    x + (mu * x * dt + sigma * x * dw + half_sigma_sq * x * (dw * dw - dt))
}

pub fn run_milstein(
    dw: &[f64],
    x0: f64,
    dt: f64,
    n_paths: usize,
    n_steps: usize,
    mu: f64,
    sigma: f64,
    terminal: &mut [f64],
) {
    let half_sigma_sq = 0.5 * sigma * sigma;
    for i in 0..n_paths {
        let mut x = x0;
        let row = &dw[i * n_steps..(i + 1) * n_steps];
        for s in 0..n_steps {
            x = milstein_step(x, mu, sigma, half_sigma_sq, dt, row[s]);
        }
        terminal[i] = x;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_taylor15(
    dw: &[f64],
    x0: f64,
    dt: f64,
    n_paths: usize,
    n_steps: usize,
    mu: f64,
    sigma: f64,
    terminal: &mut [f64],
) {
    let sigma_sq = sigma * sigma;
    let sigma_cu = sigma_sq * sigma;
    let half_sigma_sq = 0.5 * sigma_sq;
    let half_mu_sq_dt_sq = 0.5 * mu * mu * dt * dt;
    let mu_sigma_dt = mu * sigma * dt;
    let sigma_cu_over_6 = sigma_cu / 6.0;
    let half_sigma_cu_dt = 0.5 * sigma_cu * dt;

    for i in 0..n_paths {
        let mut x = x0;
        let row = &dw[i * n_steps..(i + 1) * n_steps];
        for s in 0..n_steps {
            let dw_s = row[s];
            let dw_sq = dw_s * dw_s;
            let dw_cu = dw_sq * dw_s;
            x += mu * x * dt
                + sigma * x * dw_s
                + half_sigma_sq * x * (dw_sq - dt)
                + half_mu_sq_dt_sq * x
                + mu_sigma_dt * x * dw_s
                + sigma_cu_over_6 * x * dw_cu
                - half_sigma_cu_dt * x * dw_s;
        }
        terminal[i] = x;
    }
}
