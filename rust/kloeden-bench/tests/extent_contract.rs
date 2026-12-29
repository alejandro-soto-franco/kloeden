use kloeden_bench::fixture_extent;
use tarskian::{Op, Program};

#[test]
fn tarskian_extent_witness() {
    let p = Program::checked(vec![Op::A, Op::B, Op::Mul, Op::Lit(8), Op::Mul]).unwrap();
    let mut values = vec![0, 1, 2, 3, 7, 8, 9, 1024, u64::MAX];
    for exponent in 1..=63 {
        let v = 1u64 << exponent;
        values.extend([v - 1, v, v + 1]);
    }
    values.sort_unstable();
    values.dedup();
    let mut n = 0;
    let mut rejected = 0;
    for &a in &values {
        for &b in &values {
            let exact = (a as u128)
                .checked_mul(b as u128)
                .and_then(|x| x.checked_mul(8));
            let expected = exact.filter(|x| *x <= isize::MAX as u128 && a >= 2 && b > 0);
            let certified = p
                .eval(a, b)
                .ok()
                .filter(|x| *x <= isize::MAX as u64 && a >= 2 && b > 0);
            assert_eq!(fixture_extent(a, b).map(|x| x as u128), expected);
            assert_eq!(certified.map(u128::from), expected);
            n += 1;
            if expected.is_none() {
                rejected += 1;
            }
        }
    }
    println!("tarskian_extent_controls={n} rejected={rejected}");
}
