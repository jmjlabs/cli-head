# cli-head

A streaming Unix `head` utility written in Rust. Outputs the first `N` lines (`-n`, default `10`) or `N` bytes (`-c`) from files or standard input, stopping immediately once the limit is satisfied.

---

## Architecture

```text
  files / stdin --> [ src/main.rs: clap Parser + Header Controller (-q/-v) ]
                                        |
                                        v
                     [ src/lib.rs: head_stream(R, W, HeadMode) ]
                                        |
                    +-------------------+-------------------+
                    | HeadMode::Bytes(n)                    | HeadMode::Lines(n)
                    v                                       v
           reader.take(n) -> io::copy             read_until(b'\n') x N iterations
           (zero extra buffering)                 (stops reading immediately at N)
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `HeadMode` enum and bounded streaming copy over `BufRead` / `Write`. |
| `src/main.rs` | CLI flag conflict resolution (`-n` vs `-c`), multi-file `==> name <==` banners, and error reporting. |
| `tests/cli.rs` | Integration tests for default 10-line output, `-c` byte slicing, and multi-file headers. |

---

## Design Decisions & Trade-Offs

- **Bounded Reads (`Read::take` & Loop Break):** Never reads beyond the requested line or byte count, allowing `cli-head` to inspect multi-gigabyte files or infinite streams (e.g., `/dev/urandom`) in microseconds.
- **Mutual Exclusion via `clap`:** Enforces `-n` and `-c` conflict at parse time (`conflicts_with = "bytes"`) for unambiguous CLI behavior.
- **Header Formatting Rules:** Suppresses headers for single inputs unless `-v` is set, enables them for multiple inputs unless `-q` is set, and only prints headers after `File::open` succeeds.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(K)` | Proportional only to the `K` bytes/lines requested, independent of total file size `N`. |
| Space Complexity | `O(L)` | Single reusable line buffer for `-n`; `O(1)` for `-c`. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-head -n 5 server.log
./target/release/cli-head -c 64 binary.dat
cat access.log | ./target/release/cli-head -n 20

make test && make lint
```

---

## Key Engineering Learnings

- **`Read::take(limit)` Is Idiomatic Bounded I/O:** Composing `take` with `io::copy` expresses exact byte limits in two lines with zero manual offset tracking.
- **Open Before Printing Headers:** Printing `==> file <==` only after `File::open` succeeds avoids corrupting stdout when one of several file arguments does not exist.
