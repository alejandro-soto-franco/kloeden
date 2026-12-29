#[test]
fn smoke() {
    use elworthy_codegen::KernelCache;
    use elworthy_expr::Expr;
    use elworthy_rt::euler_scalar_jit_cached;
    let mu = Expr::c(0.05) * Expr::state(0);
    let sigma = Expr::c(0.2) * Expr::state(0);
    let payoff = Expr::state(0);
    let mut cache = KernelCache::new();
    let est = euler_scalar_jit_cached(
        &mut cache,
        &mu,
        &sigma,
        &payoff,
        &[],
        100.0,
        1.0,
        256,
        10_000,
        20260420,
    )
    .expect("jit");
    eprintln!("elworthy smoke: mean={} stderr={}", est.mean, est.stderr);
}

#[test]
fn exact_gbm_score_on_terminal_events() {
    use elworthy_rt::from_paths::bel_delta_constant_flow_from_paths;
    let w = [-0.2_f64, 0.5];
    let terminals = w.map(|v| 100.0 * (0.03 + 0.2 * v).exp());
    assert!(terminals[0] < 100.0 && terminals[1] > 100.0);
    let estimate = bel_delta_constant_flow_from_paths(
        &terminals,
        &w,
        |x| if x > 100.0 { 1.0 } else { 0.0 },
        1.0,
        20.0,
    );
    assert!((estimate.delta.mean - 0.0125).abs() < 1e-15);
}
