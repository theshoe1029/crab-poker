## Performance Analysis
Using claude, I converted crab poker into multiple languages to see how each performed. The pure python version was 100x slower than the go version and made the entire comparison too slow so it is not included. These are the results:

### 4-card PLO, 1v1

Hands: `AsAhKsKh` vs `QcQdJcJd`

| Implementation | Avg time (s/run) | Equity (AsAhKsKh) | Equity (QcQdJcJd) |
| -------------- | ---------------: | ----------------: | ----------------: |
| C              |           0.2142 |            0.6338 |            0.3662 |
| C++            |           0.2350 |            0.6338 |            0.3662 |
| Cython         |           0.2655 |            0.6338 |            0.3662 |
| Rust           |           0.3611 |            0.6338 |            0.3662 |
| Go             |           0.6009 |            0.6338 |            0.3662 |

### 4-card PLO, 3-way

Hands: `AsAhKsKh` vs `QcQdJcJd` vs `Tc9d8h7s`

| Implementation | Avg time (s/run) | Equity (AsAhKsKh) | Equity (QcQdJcJd) | Equity (Tc9d8h7s) |
| -------------- | ---------------: | ----------------: | ----------------: | ----------------: |
| C              |           0.2101 |            0.4689 |            0.3143 |            0.2168 |
| C++            |           0.2259 |            0.4689 |            0.3143 |            0.2168 |
| Cython         |           0.2573 |            0.4689 |            0.3143 |            0.2168 |
| Rust           |           0.3374 |            0.4689 |            0.3143 |            0.2168 |
| Go             |           0.5395 |            0.4689 |            0.3143 |            0.2168 |

### 5-card PLO, 1v1

Hands: `AsAhKsKhQs` vs `JcJdTc9d8h`

| Implementation | Avg time (s/run) | Equity (AsAhKsKhQs) | Equity (JcJdTc9d8h) |
| -------------- | ---------------: | ------------------: | ------------------: |
| C              |           0.2975 |              0.5615 |              0.4385 |
| C++            |           0.3196 |              0.5615 |              0.4385 |
| Cython         |           0.3597 |              0.5615 |              0.4385 |
| Rust           |           0.4698 |              0.5615 |              0.4385 |
| Go             |           0.7531 |              0.5615 |              0.4385 |

### 5-card PLO, 3-way

Hands: `AsAhKsKhQs` vs `JcJdTc9d8h` vs `7c6d5h4s3c`

| Implementation | Avg time (s/run) | Equity (AsAhKsKhQs) | Equity (JcJdTc9d8h) | Equity (7c6d5h4s3c) |
| -------------- | ---------------: | ------------------: | ------------------: | ------------------: |
| C              |           0.2461 |              0.3620 |              0.3781 |              0.2599 |
| C++            |           0.2621 |              0.3620 |              0.3781 |              0.2599 |
| Cython         |           0.2928 |              0.3620 |              0.3781 |              0.2599 |
| Rust           |           0.3828 |              0.3620 |              0.3781 |              0.2599 |
| Go             |           0.5920 |              0.3620 |              0.3781 |              0.2599 |

## Observations

As mentioned above, the pure python version was so much slower than the other options it wasn't worth being included in the comparison. On the other hand, Cython actually peformed better than the Rust version and was closest to C/C++ performance.

Interestingly, the Rust version is consistently slower than the C/C++ based versions. I can't find any obvious implementation differences. The reasoning claude came up with is at the machine code level Rust is slightly less efficient at accessing the lookup tables which seems reasonable. I've always been told Rust performs almost identically to C/C++ so it was very interesting to see that not hold up for this project.