// SPDX-License-Identifier: MIT OR Apache-2.0
#include "kloeden/buffer.hpp"
#include "kloeden/schemes.hpp"
#include <bit>
#include <cmath>
#include <iostream>
#include <vector>

int main(int argc, char** argv) {
    if (argc != 2) return 2;
    const auto f = kloeden::load_fixture(argv[1]);
    const auto& m = f.meta();
    std::vector<double> result(m.n_paths);
    const kloeden::GBM p{0.05, 0.2};
    for (auto run : {kloeden::gbm_euler_scalar, kloeden::gbm_milstein_scalar, kloeden::gbm_taylor15_scalar}) {
        run(f.dw().data(), m.x0, m.dt, m.n_paths, m.n_steps, p, result.data());
        for (const auto value : result) {
            if (!std::isfinite(value)) return 1;
            const auto bits = std::bit_cast<std::uint64_t>(value);
            for (unsigned j=0; j<8; ++j) std::cout.put(static_cast<char>((bits >> (8*j)) & 0xff));
        }
    }
    return std::cout ? 0 : 1;
}
