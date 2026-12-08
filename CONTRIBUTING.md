# Contributing to SysPrint

Thanks for your interest in contributing to **SysPrint**!  
This project focuses on speed, simplicity, and minimal overhead, inspired by Linux kernel development practices. Please read these guidelines before submitting an issue or pull request.

---

## 1. Language & Communication

* **English only:** All issues, pull requests, commit messages, and code comments must be written in English.
* **No grammar policing:** Broken English or machine-translated text (DeepL, Google Translate, etc.) is completely fine. Clarity and technical substance matter much more than perfect grammar.

---

## 2. Core Rules

* **Zero new crates (no bloat):** Do **not** add new external crates to `Cargo.toml`. Everything should be implemented using `std`, existing dependencies, or native OS APIs (Win32, `/proc`, `sysinfo`, etc.). Extra dependencies are considered bloat and will be rejected.
* **Clean builds:** Code must compile with **zero warnings** (`cargo check` / `cargo build --release`).
* **Keep commits atomic:** One logical change per commit. Follow the subsystem commit style (e.g., `feat(gpu): ...`, `fix(config): ...`, `perf(memory): ...`).

---

## 3. Performance Benchmarks (`hyperfine`)
**Include the Before and After `hyperfine`output directly in your pull request description so any performance impact is clearly visible!!!!!!**

Performance is a core feature of SysPrint. If your PR touches runtime logic, hardware detection, or rendering, you **must** provide before-and-after benchmarks using [`hyperfine`](https://github.com/sharkdp/hyperfine)

Run benchmarks on a `--release` build in both **default mode** and **fast mode**:

```bash
# Default mode
hyperfine --warmup 5 './target/release/sysprint'
```

``` bash
# Fast mode
hyperfine --warmup 5 './target/release/sysprint --fast-mode'
```

