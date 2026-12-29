// SPDX-License-Identifier: MIT OR Apache-2.0
#pragma once

#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <span>
#include <stdexcept>
#include <string>
#include <vector>
#include <utility>

namespace kloeden {

struct Meta {
    std::uint64_t seed;
    std::uint64_t n_paths;
    std::uint64_t n_steps;
    double dt;
    double t;
    double x0;
    std::string rng_family;
    std::string sha256;
};

class Fixture {
public:
    Fixture(Meta meta, std::vector<double> values)
        : meta_(std::move(meta)), values_(std::move(values)) {}

    const Meta& meta() const noexcept { return meta_; }
    std::span<const double> dw() const noexcept { return values_; }

private:
    Meta meta_;
    std::vector<double> values_;
};

// Loads fixtures/brownian_increments.{bin,meta} from the given directory,
// verifies sha256, and returns a Fixture owning decoded immutable values.
// Throws std::runtime_error on any mismatch.
Fixture load_fixture(const std::filesystem::path& dir);

} // namespace kloeden
