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

## 4. Special Thanks / Credits

If you make a meaningful contribution to **SysPrint** - such as a new feature, OS or window manager support, a major refactor, a bugfix, or an ASCII logo - you earn a spot in the **Special Thanks** section of `CREDITS.md`.

**Self-inclusion rule:** We don't add contributors automatically. **You must add yourself** to the `Special Thanks` list in `CREDITS.md` as part of your Pull Request. Keep the existing formatting and write a brief, accurate summary of what you added or fixed.

## 5. AI-generated code

- If you write code with AI, mention it in the PR.
- AI-generated code gets a stricter review.
- If AI was only used for minor help, no need to mention it.

## 6. Where to submit issues and PRs
Please open issues and pull requests on GitHub (`https://github.com/MBKCHEL/SysPrint`).
The Codeberg repository is primarily a mirror, so contributions there may be delayed.
