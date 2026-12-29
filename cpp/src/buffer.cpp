// SPDX-License-Identifier: MIT OR Apache-2.0
#include "kloeden/buffer.hpp"

#include <openssl/sha.h>

#include <bit>
#include <cmath>
#include <limits>
#include <vector>
#include <unordered_set>
#include <format>
#include <fstream>
#include <sstream>
#include <stdexcept>
#include <string>

namespace kloeden {

namespace {

std::string trim(std::string s) {
    while (!s.empty() && (s.back() == ' ' || s.back() == '\t' || s.back() == '\n' || s.back() == '\r')) s.pop_back();
    std::size_t i = 0;
    while (i < s.size() && (s[i] == ' ' || s[i] == '\t')) ++i;
    return s.substr(i);
}

std::string strip_quotes(std::string s) {
    if (s.size() >= 2 && s.front() == '"' && s.back() == '"') return s.substr(1, s.size() - 2);
    return s;
}

std::uint64_t parse_u64(const std::string& text) {
    if (text.empty() || text.find_first_not_of("0123456789") != std::string::npos) {
        throw std::runtime_error("invalid unsigned metadata value");
    }
    std::size_t pos = 0;
    const auto value = std::stoull(text, &pos);
    if (pos != text.size()) throw std::runtime_error("invalid unsigned metadata value");
    return value;
}

double parse_f64(const std::string& text) {
    std::size_t pos = 0;
    const auto value = std::stod(text, &pos);
    if (pos != text.size()) throw std::runtime_error("invalid float metadata value");
    return value;
}

// Minimal TOML-subset parser: one `key = value` per line, strings in quotes,
// numbers as-is. Enough for the flat Meta schema.
Meta parse_meta(const std::filesystem::path& path) {
    std::ifstream in(path);
    if (!in) throw std::runtime_error(std::format("cannot open {}", path.string()));
    Meta m{};
    std::string line;
    std::unordered_set<std::string> seen;
    while (std::getline(in, line)) {
        auto eq = line.find('=');
        if (eq == std::string::npos) continue;
        auto key = trim(line.substr(0, eq));
        auto val = trim(line.substr(eq + 1));
        if (!seen.insert(key).second) throw std::runtime_error("duplicate metadata key");
        if (key == "seed") m.seed = parse_u64(val);
        else if (key == "n_paths") m.n_paths = parse_u64(val);
        else if (key == "n_steps") m.n_steps = parse_u64(val);
        else if (key == "dt") m.dt = parse_f64(val);
        else if (key == "t") m.t = parse_f64(val);
        else if (key == "x0") m.x0 = parse_f64(val);
        else if (key == "rng_family") m.rng_family = strip_quotes(val);
        else if (key == "sha256") m.sha256 = strip_quotes(val);
    }
    for (const auto* key : {"seed", "n_paths", "n_steps", "dt", "t", "x0", "rng_family", "sha256"}) {
        if (!seen.contains(key)) throw std::runtime_error("missing metadata key");
    }
    return m;
}

std::string hex_sha256(const unsigned char* data, std::size_t len) {
    unsigned char digest[SHA256_DIGEST_LENGTH];
    SHA256(data, len, digest);
    std::ostringstream oss;
    oss << std::hex;
    for (unsigned char b : digest) {
        oss << ((b < 0x10) ? "0" : "") << static_cast<int>(b);
    }
    return oss.str();
}

} // namespace

Fixture load_fixture(const std::filesystem::path& dir) {
    auto meta = parse_meta(dir / "brownian_increments.meta");
    static_assert(sizeof(double) == 8 && std::numeric_limits<double>::is_iec559);
    if (meta.n_paths < 2 || meta.n_steps == 0
        || !(std::isfinite(meta.dt) && meta.dt > 0.0
             && std::isfinite(meta.t) && meta.t > 0.0
             && std::isfinite(meta.x0) && meta.x0 > 0.0)) {
        throw std::runtime_error("invalid fixture dimensions or scalars");
    }
    const auto covered = meta.dt * static_cast<double>(meta.n_steps);
    if (!std::isfinite(covered) ||
        std::abs(covered - meta.t) > 8 * std::numeric_limits<double>::epsilon() * meta.t) {
        throw std::runtime_error("inconsistent fixture horizon");
    }
    constexpr auto limit = static_cast<std::uint64_t>(std::numeric_limits<std::ptrdiff_t>::max());
    if (meta.n_paths > limit / 8 / meta.n_steps) {
        throw std::runtime_error("fixture byte extent overflows");
    }
    const auto n = static_cast<std::size_t>(meta.n_paths * meta.n_steps);
    const auto expected = n * 8;
    const auto path = dir / "brownian_increments.bin";
    if (std::filesystem::file_size(path) != expected) {
        throw std::runtime_error("fixture byte extent mismatch");
    }
    std::ifstream in(path, std::ios::binary);
    std::vector<unsigned char> bytes(expected);
    if (!in.read(reinterpret_cast<char*>(bytes.data()), static_cast<std::streamsize>(expected))
        || in.peek() != std::char_traits<char>::eof()) {
        throw std::runtime_error("fixture changed or truncated during read");
    }
    if (hex_sha256(bytes.data(), bytes.size()) != meta.sha256) {
        throw std::runtime_error("fixture SHA-256 mismatch");
    }
    std::vector<double> values;
    values.reserve(n);
    for (std::size_t i = 0; i < expected; i += 8) {
        std::uint64_t word = 0;
        for (unsigned j = 0; j < 8; ++j) word |= static_cast<std::uint64_t>(bytes[i+j]) << (8*j);
        const auto x = std::bit_cast<double>(word);
        if (!std::isfinite(x)) throw std::runtime_error("nonfinite Brownian increment");
        values.push_back(x);
    }
    return Fixture(std::move(meta), std::move(values));
}

} // namespace kloeden
