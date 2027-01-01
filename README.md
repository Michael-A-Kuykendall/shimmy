**Languages / 语言 / 語言:** English · [简体中文](docs/zh-CN/README.md) · [繁體中文](docs/zh-TW/README.md)

<div align="center">
  <img src="https://raw.githubusercontent.com/Michael-A-Kuykendall/shimmy/main/assets/shimmy-logo.png" alt="Shimmy Logo" width="300" height="auto" />

  # Shimmy — Local Inference, OpenAI-Compatible

  ### 🔒 Local GPU inference — Rust/WGSL application 🚀

  [![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
  [![Security](https://img.shields.io/badge/Security-profile--reviewed-blue)](https://github.com/Michael-A-Kuykendall/shimmy/security)
  [![CI](https://github.com/Michael-A-Kuykendall/shimmy/actions/workflows/ci.yml/badge.svg)](https://github.com/Michael-A-Kuykendall/shimmy/actions/workflows/ci.yml)
  [![Crates.io](https://img.shields.io/crates/v/shimmy.svg)](https://crates.io/crates/shimmy)
  [![Downloads](https://img.shields.io/crates/d/shimmy.svg)](https://crates.io/crates/shimmy)
  [![Rust](https://img.shields.io/badge/rust-stable-brightgreen.svg)](https://rustup.rs/)
  [![GitHub Stars](https://img.shields.io/github/stars/Michael-A-Kuykendall/shimmy?style=social)](https://github.com/Michael-A-Kuykendall/shimmy/stargazers)
  [![💝 Sponsor this project](https://img.shields.io/badge/💝_Sponsor_this_project-ea4aaa?style=for-the-badge&logo=github&logoColor=white)](https://github.com/sponsors/Michael-A-Kuykendall)
  [![Trans rights](https://pride-badges.pony.workers.dev/static/v1?label=trans%20rights&stripeWidth=6&stripeColors=5BCEFA,F5A9B8,FFFFFF,F5A9B8,5BCEFA)](https://translifeline.org/)
  [![LGBTQ+ friendly](https://pride-badges.pony.workers.dev/static/v1?label=lgbtq%2B%20friendly&stripeWidth=6&stripeColors=E40303,FF8C00,FFED00,008026,24408E,732982)](https://www.thetrevorproject.org/)

</div>

## Shimmy 2.7.2

Shimmy is a local GGUF inference server and CLI. This version uses **Airframe 0.4.8** and **shimmyjinja 0.6.0**. It fixes Qwen3 chat rendering. Unsupported response formats return HTTP 400. Unsupported template constructs return HTTP 422 with the construct name. The server accepts tool lists without passing them to the model. Tool calling is not implemented. See [release notes](CHANGELOG.md) and [client guidance](docs/API.md).

**Default dependency licensing:** Shimmy → Airframe → libfse. Shimmy is Apache-2.0; Airframe and airframe-observe are MIT; ShimmyTok is MIT OR Apache-2.0. The [libfse 0.1.4 additional Apache-2.0 grant](https://github.com/Michael-A-Kuykendall/airframe/blob/8efb1e7a830b0822cfc5ac1b121e149948d5ffe3/crates/libfse/LICENSE-GRANT-0.1.4.md) permits commercial use, modification, redistribution and incorporation into products without separate commercial permission. The original crates.io archive and metadata remain unchanged. Preserve component and third-party notices; see [stack licensing](LICENSING.md).

## Install and run

See [native downloads and checksum instructions](docs/BINARY_INSTALL.md).

Install the versioned crate with a Rust toolchain:

```bash
cargo install shimmy --version 2.7.2 --locked
shimmy --version
shimmy --ctx 512 --kv-quant f32 serve --model-path /path/to/model.gguf --bind 127.0.0.1:11435
```

Use a verified admitted fixture in place of the path. A working Rust toolchain
and GPU driver are required. The fast profile does not provide inference.
For containers, use the [versioned image](README-DOCKER.md). Verify the installed version.

See [quickstart](docs/quickstart.md) for model hashes, listing, requests and
network access. Simplified and Traditional Chinese guides are linked above; English remains the authoritative technical contract.

## Correctness and support

A model is supported only if the engine admits it and its chat template produces the same token IDs as the reference renderer, token for token. The listed-template tests cover 15 cases across three models, six per Qwen3 model and three for Llama 3.2 3B.

The [exact fixture matrix](docs/SUPPORTED_MODELS.md) covers selected
Qwen3-0.6B/Qwen3-1.7B and Llama 3.2 3B Q4_K_M cases, with independent FP32 full
logits, maximum absolute 0.1/RMS 0.03 gates and matching measured greedy decisions.
These are bounded model/context/mode results, not universal family support.

F32 KV and reference kernels define the validated path. Parsing metadata,
tokenizers or quantization is not certification. Gemma2, MoE, MLA, recurrent,
state-space and multimodal executors are not enabled.
INT4/TurboShimmy and experimental kernels remain excluded and rejected.

**Released Shimmy 2.6.7 / Airframe 0.4.6:** the qualified Apple M1 (Virtual) / Apple Paravirtual Metal / macOS 15.8.2 path passed **198/198** full-logit comparisons and integrated HTTP/state gates with frozen FP32 tolerances. This correction is included in the released Airframe 0.4.6 engine. See [certification and exact model scope](docs/CERTIFICATION.md) and the [release evidence](docs/releases/apple-metal-m1-2026-11.md). Earlier NVIDIA RTX 4070 Laptop tests under WSL did not record the backend. Current builds on that machine report OpenGL over D3D12. **Physical M4 and Qwen3.5-9B on M4 remain NOT_RUN; Qwen3.5 execution is unsupported.** The historical intermittent 8K stall root cause, watchdog cleanup, WSL device destruction and active-generation device-loss investigations remain open. Untested platforms/models, extended-context Llama and experimental modes remain NOT_RUN.
No universal determinism, startup, multi-GPU, memory or speed guarantee is made.

## Known limitations

On macOS and OpenGL backends, Airframe processes prompts in chunks of at most 64 tokens. `SHIMMY_PREFILL_CHUNK` sets the requested chunk size. Values above 64 are capped on these platforms.

Requests take longer when another application is using most of the GPU. At 98% GPU utilization, requests took tens of seconds in our tests. A token embedding readback times out with HTTP 503 (`gpu_execution_failed`) only if the GPU does not respond within 30 seconds. The server stays up.

## Server contract

Selected OpenAI-compatible endpoints provide model listing, JSON chat/text
completions and explicit **chat-only SSE**. Chat defaults to JSON; text
streaming rejects. Usage, stop/finish metadata and typed errors are part of
the tested contract. This is not every OpenAI endpoint/SDK feature.

Loopback can run without a key. Non-loopback binds require SHIMMY_API_KEY;
browser origins require SHIMMY_ALLOWED_ORIGINS. With a key, routes except
GET /health require credentials; origin checks still apply to health.
Use TLS and appropriate network access controls remotely.
Lazy loading is the default; optional selected-model warm-up shifts cold work
before readiness without eliminating it or guaranteeing stability.

## Documentation

- [Quickstart](docs/quickstart.md) and [configuration](docs/CONFIGURATION.md)
- [API](docs/API.md), [compatibility](docs/OPENAI_COMPAT.md) and [integration](docs/INTEGRATION.md)
- [Model scope](docs/SUPPORTED_MODELS.md), [certification](docs/CERTIFICATION.md) and [quantization](docs/QUANTIZATION.md)
- [Context capacity](docs/EXTENDED_CONTEXT.md) and [templates](docs/CHAT_TEMPLATES.md)
- [Docker scope](README-DOCKER.md), [Windows scope](docs/WINDOWS_GPU_BUILD_GUIDE.md) and [troubleshooting](docs/TROUBLESHOOTING.md)
- [Security](SECURITY.md), [release process](RELEASE_PROCESS.md) and [release gates](RELEASE_GATES_CHECKLIST.md)
- [Developer guide](DEVELOPERS.md), [contribution policy](CONTRIBUTING.md) and [roadmap](ROADMAP.md)

**Wiki notice:** The separate [GitHub Wiki](https://github.com/Michael-A-Kuykendall/shimmy/wiki) contains historical pre-2.6.7 instructions. For current installation, supported models, security policy and feature availability, use the maintained documents linked above; old llama.cpp/MLX/MoE commands and family-wide GPU claims fall outside the 2.7.2 support contract.

Shimmy source is Apache-2.0. Airframe runtime and Observe are MIT; ShimmyTok is dual-licensed. libfse 0.1.4 is covered by the [additional Apache-2.0 grant](https://github.com/Michael-A-Kuykendall/airframe/blob/8efb1e7a830b0822cfc5ac1b121e149948d5ffe3/crates/libfse/LICENSE-GRANT-0.1.4.md), permitting commercial use without separate permission. Preserve applicable component, dependency and model terms; see [stack licensing](LICENSING.md).

## Support

This project is independently maintained. Component licensing terms described above apply. Sponsorship helps fund ongoing development, certification, compatibility work, and releases.

[Sponsor on GitHub](https://github.com/sponsors/Michael-A-Kuykendall) · [Buy Me a Coffee](https://www.buymeacoffee.com/michaelakuykendall)

Any amount is appreciated. Suggested tiers:

- **$5/month** — Thanks
- **$15/month** — Supporter
- **$50/month** — Backer
- **Custom** — [Email for invoicing](mailto:michaelallenkuykendall@gmail.com)

---

## License & Philosophy

Shimmy server code: Apache-2.0 — see [LICENSE](LICENSE). The default dependency stack permits commercial use under its component terms, including the [libfse additional grant](https://github.com/Michael-A-Kuykendall/airframe/blob/8efb1e7a830b0822cfc5ac1b121e149948d5ffe3/crates/libfse/LICENSE-GRANT-0.1.4.md). See [stack licensing](LICENSING.md); original published archives remain unchanged.

**Promise**: This will never become a paid product.

Shimmy is infrastructure: it should be invisible. Reliability through comprehensive validation and property-based testing.

---

**Maintainer**: Michael A. Kuykendall · **Mission**: Making local model inference simple and reliable

---

## Support

This project is a safe space. Trans rights are human rights.

If you or someone you love needs support:

- [The Trevor Project](https://www.thetrevorproject.org/) — 24/7 for LGBTQ+ young people. Call 1-866-488-7386 or text START to 678-678
- [Trans Lifeline](https://translifeline.org/) — peer support run by and for trans people. US: 877-565-8860
- [988 Suicide & Crisis Lifeline](https://988lifeline.org/) — call or text 988
