# radon

Version 0.1.0

Rust implementation of the libpHash Radon image digest using 180 central projections.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| pHash | **21.74%** | 0.72×–1.56× | 5/6 | 6/6 |

**Slower case.** On 640×480 noise B, Rust took **39.31% more time** than pHash in the main run.

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-radon.git --branch main radon
```

```rust
use radon::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = radon::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<u8>` holds 40 coefficient bytes. Center both vectors by subtracting their means and find the highest normalized correlation across circular shifts. The source comparator scores zero when either centered vector has zero norm.

The algorithm smooths the luma plane, samples 180 lines through the image center and transforms their normalized variances. A constant variance profile yields 40 zero bytes.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. pHash

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **11.05% less** | 1.12× | 311.201 | 349.845 |
| 512×512 noise | **35.85% less** | 1.56× | 7,583.337 | 11,821.762 |
| 512×512 pattern | **30.97% less** | 1.45× | 7,223.701 | 10,464.751 |
| 640×480 noise | **18.46% less** | 1.23× | 9,109.217 | 11,171.016 |
| 640×480 noise B | **39.31% more** | 0.72× | 14,777.08 | 10,607.524 |
| 1024×1024 noise | **25.02% less** | 1.33× | 25,860.71 | 34,490.191 |

**640×480 noise B.** Rust took more time in the main run. A separate check alternated both implementations on one logical CPU. Rust had the lower median in all 12 pairs of 51 calls, with the same 40 bytes on every call. The table above keeps the main result.

| Repeat | Calls | Median µs | p95 µs |
| --- | ---: | ---: | ---: |
| Rust | 612 | 10,855.071 | 21,361.657 |
| pHash | 612 | 15,729.34 | 27,943.886 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 492.1 | 437.1 | 3213.4 |
| 512×512 noise | 13,811 | 34,273 | 131.9 |
| 512×512 pattern | 14,098 | 19,574 | 138.4 |
| 640×480 noise | 17,997 | 16,048 | 109.8 |
| 640×480 noise B | 25,223 | 12,028 | 67.67 |
| 1024×1024 noise | 36,283 | 41,697 | 38.67 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 562.1 | 364.0 | 2.03 | 2.43 | 1.30 | 7.20 |
| 512×512 noise | 7359.0 | 14,186 | 2.94 | 4.65 | 2.21 | 8.52 |
| 512×512 pattern | 7262.9 | 12,134 | 2.94 | 4.64 | 2.21 | 8.52 |
| 640×480 noise | 10,607 | 12,326 | 3.27 | 5.09 | 2.54 | 8.56 |
| 640×480 noise B | 8980.9 | 10,861 | 3.32 | 5.00 | 2.59 | 8.56 |
| 1024×1024 noise | 28,739 | 36,339 | 6.09 | 11.43 | 5.36 | 12.27 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 61,736 | 4,352 | 3 / 0 | 4,392 | 40 |
| 512×512 noise | 786,432 | 319,784 | 264,192 | 3 / 0 | 264,232 | 40 |
| 512×512 pattern | 786,432 | 319,784 | 264,192 | 3 / 0 | 264,232 | 40 |
| 640×480 noise | 921,600 | 364,840 | 309,760 | 3 / 0 | 309,800 | 40 |
| 640×480 noise B | 921,600 | 364,840 | 309,760 | 3 / 0 | 309,800 | 40 |
| 1024×1024 noise | 3,145,728 | 1,106,216 | 1,052,672 | 3 / 0 | 1,052,712 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 601.0 | 37.66 | 562.1 | 0 | 97.40% | 160 | 0 | 3 |
| 512×512 noise | 7647.7 | 98.90 | 7359.0 | 0 | 100.01% | 7 | 0 | 0 |
| 512×512 pattern | 7406.5 | 103.8 | 7262.9 | 0 | 100.01% | 7 | 0 | 0 |
| 640×480 noise | 8677.0 | 96.49 | 10,591 | 15.71 | 99.98% | 7 | 1 | 1 |
| 640×480 noise B | 18,388 | 59.48 | 8980.9 | 0 | 100.01% | 7 | 1 | 0 |
| 1024×1024 noise | 30,344 | 116.0 | 28,738 | 1.14 | 100.00% | 7 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.80 | 2.03 | 1.26 | 132 | 57,600 |
| 512×512 noise | 2.46 | 2.94 | 2.16 | 132 | 57,600 |
| 512×512 pattern | 2.46 | 2.94 | 2.16 | 132 | 57,600 |
| 640×480 noise | 2.81 | 3.27 | 2.50 | 132 | 57,600 |
| 640×480 noise B | 2.86 | 3.32 | 2.55 | 132 | 57,600 |
| 1024×1024 noise | 4.92 | 6.09 | 5.31 | 132 | 57,600 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. Noise B uses seed 7917. The pattern combines gradients, XOR and products of pixel coordinates.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

Rust accumulates each line’s sample count, sum and sum of squares during interpolation, eliminating the reference’s projection image and its copy. It rounds each interpolated value to a byte before updating those sums and reuses the cosine table for all 40 output coefficients. The projection uses bilinear sampling. Following integer coordinates by quadrant can produce different digest bytes.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [pHash reference source](https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-radon/blob/main/LICENSE).
