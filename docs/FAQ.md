# FAQ — Shimmy 2.7.1

**Which models work?** Only the exact executed dense fixtures and modes in
[SUPPORTED_MODELS](SUPPORTED_MODELS.md) have the recorded numerical evidence.
Discovery, tokenization and Q4_K_M parsing are not inference certification.

**Can I use Gemma, MoE or Qwen3.5 hybrid models?** Those executors are not enabled
by this dense foundation. Unsupported graphs must reject.

**Does fast mean a CPU inference engine?** No. The no-default-features fast
profile is for non-inference checks. Compatibility/backend flags do not restore
removed engines.

**Are Metal, Windows, Linux and WSL all certified?** No. The released 2.6.7/0.4.6 stack passed 198/198 full-logit comparisons on Apple M1 (Virtual) / Paravirtual Metal and bounded numerical checks on NVIDIA WSL. Native CLI/install validation across Linux, Windows and macOS is **not** general GPU correctness certification. Physical M4 and other unexecuted platforms remain NOT_RUN. Both WSL device-destruction and active-generation device-loss investigations remain open.

**Can I enable INT4 for lower memory?** It is outside the validated contract and
rejected. Use F32 KV/reference kernels; no compression or quality promise is made.

**How do I install 2.7.1?** Follow the [download guide](BINARY_INSTALL.md) or run `cargo install shimmy --version 2.7.1 --locked`. See the [Docker guide](../README-DOCKER.md) for the current image tag.
See [quickstart](quickstart.md).

**Why does first use take longer?** Lazy loading and initial GPU work happen
before generation. Optional warm-up shifts work to startup. Neither a health
response nor adapter detection proves model readiness.

**Why is remote access rejected?** Non-loopback binds need a private API key;
browser origins must be explicitly allowed. See [configuration](CONFIGURATION.md).

**Why SSE instead of JSON?** Chat SSE requires stream:true; omitted/false returns
JSON. Text-completion streaming rejects. See [API](API.md).

**Can I submit a PR?** The project is open source, not open contribution.
Email first for co-maintainer approval; see [CONTRIBUTING](../CONTRIBUTING.md).

## Chat requests in 2.7.1

- **HTTP 400** (`unsupported_response_format`) means the requested output format is unavailable. Omit `response_format` or send `{"type":"text"}`. Validate structured output in your client.
- **HTTP 422** for an unsupported template names the construct. Use a [listed GGUF](SUPPORTED_MODELS.md) and a message history its template supports. For example, remove tool replies from Llama 3.2 3B history when the error names `tojson`.
- Shimmy accepts `tools` but does not pass the list to the model. Tool calling is not implemented.
