// SPDX-License-Identifier: MIT OR Apache-2.0
#include <cmath>
#include <cstdlib>
#include <filesystem>
#include <gtest/gtest.h>

#include "kloeden/buffer.hpp"
#include "kloeden/digital.hpp"

namespace {

std::filesystem::path fixtures_dir() {
    if (auto env = std::getenv("KLOEDEN_FIXTURES_DIR")) return std::filesystem::path(env);
    return std::filesystem::current_path() / ".." / "fixtures";
}

// Analytic digital-delta for GBM, K = S_0, mu=0.05, sigma=0.2, T=1:
// d_2 = (mu - sigma^2/2) * sqrt(T) / sigma = 0.15
// n(d_2) = 0.39447
// Delta = n(d_2) / (S_0 * sigma * sqrt(T)) = 0.019724
double analytic_delta(double x0, double t) {
    const double d2 = (0.05 - 0.5*0.2*0.2)*std::sqrt(t)/0.2;
    return std::exp(-0.5*d2*d2)/(std::sqrt(2*std::acos(-1.0))*x0*0.2*std::sqrt(t));
}

} // namespace

TEST(GbmDigitalNaivePathwise, ReturnsZero) {
    auto fx = kloeden::load_fixture(fixtures_dir());
    const auto& m = fx.meta();
    kloeden::GBM p{.mu = 0.05, .sigma = 0.2};
    auto est = kloeden::gbm_digital_naive_pathwise(
        fx.dw().data(), m.x0, m.dt, m.x0, m.n_paths, m.n_steps, p);
    EXPECT_EQ(est.mean, 0.0) << "naive pathwise must literally return 0 per path";
    EXPECT_EQ(est.stderr, 0.0);
}

TEST(GbmDigitalBelLr, MatchesAnalyticWithin4Sigma) {
    auto fx = kloeden::load_fixture(fixtures_dir());
    const auto& m = fx.meta();
    kloeden::GBM p{.mu = 0.05, .sigma = 0.2};
    auto est = kloeden::gbm_digital_bel_lr(
        fx.dw().data(), m.x0, m.dt, m.x0, m.n_paths, m.n_steps, p);
    const double analytic = analytic_delta(m.x0,m.t);
    const double diff = std::fabs(est.mean - analytic);
    EXPECT_LE(diff, 4.0 * est.stderr)
        << "mean=" << est.mean << " analytic=" << analytic
        << " stderr=" << est.stderr;
}


TEST(GbmDigitalBelLr, ExactNotEulerTerminal) {
    // With T=1 and W=-0.2 the exact terminal is below X0, but Euler is above.
    const double dw[] = {-0.2, 0.5};
    const kloeden::GBM p{.mu=0.05, .sigma=0.2};
    const auto estimate = kloeden::gbm_digital_bel_lr(dw,100.0,1.0,100.0,2,1,p);
    EXPECT_NEAR(estimate.mean, 0.0125, 1e-15);
    EXPECT_NEAR(estimate.stderr, 0.0125, 1e-15);
}
