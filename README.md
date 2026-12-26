# perceptual-radon

Rust implementation of the libpHash Radon image digest using 180 central projections.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-radon.git perceptual-radon
```

```rust
use perceptual_radon::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_radon::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<u8>` holds 40 coefficient bytes. Center both vectors by subtracting their means and find the highest normalized correlation across circular shifts. The source comparator scores zero when either centered vector has zero norm.

The algorithm smooths the luma plane, samples 180 lines through the image center and transforms their normalized variances. A constant variance profile yields 40 zero bytes.

## Implementation notes

Rust accumulates each line’s sample count, sum and sum of squares during interpolation, eliminating the reference’s projection image and its copy. It rounds each interpolated value to a byte before updating those sums and reuses the cosine table for all 40 output coefficients. The `e5bdad184` profile samples lines bilinearly, while pHash 0.9.4 and 0.9.6 follow integer coordinates by quadrant and can produce different digest bytes.

## Performance and resource use

The v7 run checked all 6 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. Noise B uses seed 7917. The pattern combines gradients, XOR and products of pixel coordinates.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and pHash e5bdad184

All 6 outputs matched. Rust had a lower median in 5 of 6 cases. The reference had a lower median on 640×480 noise B. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 289.2 | 311.2 | 492.1 | 349.8 | 437.1 | 1.124× | 3213.4 |
| 512×512 noise | 6426.0 | 7583.3 | 13,811 | 11,822 | 34,273 | 1.559× | 131.9 |
| 512×512 pattern | 6715.9 | 7223.7 | 14,098 | 10,465 | 19,574 | 1.449× | 138.4 |
| 640×480 noise | 7480.7 | 9109.2 | 17,997 | 11,171 | 16,048 | 1.226× | 109.8 |
| 640×480 noise B | 7427.9 | 14,777 | 25,223 | 10,608 | 12,028 | 0.718× | 67.67 |
| 1024×1024 noise | 22,281 | 25,861 | 36,283 | 34,490 | 41,697 | 1.334× | 38.67 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 562.1 | 364.0 | 2.03 | 2.43 | 1.30 | 7.20 |
| 512×512 noise | 7359.0 | 14,186 | 2.94 | 4.65 | 2.21 | 8.52 |
| 512×512 pattern | 7262.9 | 12,134 | 2.94 | 4.64 | 2.21 | 8.52 |
| 640×480 noise | 10,607 | 12,326 | 3.27 | 5.09 | 2.54 | 8.56 |
| 640×480 noise B | 8980.9 | 10,861 | 3.32 | 5.00 | 2.59 | 8.56 |
| 1024×1024 noise | 28,739 | 36,339 | 6.09 | 11.43 | 5.36 | 12.27 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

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

### Repeat on 640×480 noise B

The main run above measured Rust and pHash at different times. A separate check alternated the order of the two implementations on one logical CPU in 12 pairs of 51 calls. The Rust median was lower in 12 pairs. Both implementations produced the same 40 bytes in every call. The original result is retained above.

| Implementation | Calls | Median µs | p95 µs |
| --- | ---: | ---: | ---: |
| Rust | 612 | 10,855.1 | 21,361.7 |
| pHash | 612 | 15,729.3 | 27,943.9 |

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| 640×480 noise B | pHash 0.9.4 (C++) | 9032.2 | 11,029 | 150 bits differ |
| 640×480 noise B | pHash 0.9.6 (C++) | 9086.5 | 11,644 | 150 bits differ |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-radon/blob/0fa79028d90ab1fcb73bc4d8376d07276434544b/LICENSE).
