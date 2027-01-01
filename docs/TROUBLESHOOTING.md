# Troubleshooting — Shimmy 2.7.2

Start with the installed version, exact model SHA-256, command, backend/adapter,
context/chunk/precision and sanitized error. Never publish keys, prompt data or
large captures inadvertently.

On macOS and OpenGL backends, Airframe processes prompts in chunks of at most 64 tokens. `SHIMMY_PREFILL_CHUNK` sets the requested chunk size. Values above 64 are capped on these platforms.

| Symptom | Check |
|---|---|
| Missing executable | cargo install shimmy --version 2.7.2 --locked; inspect PATH |
| Unknown model | GET /v1/models or shimmy list; use the exact registered ID |
| Invalid command | Commands include serve/list/discover/probe/bench/generate/gpu-info/init; generate needs positional NAME |
| Bind rejected | Non-loopback requires SHIMMY_API_KEY; explicit --bind controls listener |
|401 | Supply configured Bearer or x-api-key credentials |
|403 browser origin | Set exact SHIMMY_ALLOWED_ORIGINS; a valid key does not bypass origin checks |
| Unsupported model/plan | Check metadata and exact certified fixtures; do not alias families |
| Capacity error | Reduce prompt/output budget or use an already validated capacity; no silent truncation |
| No inference with fast | Build default Airframe engine; fast is non-inference |
| First request slow | Separate lazy loading/initialization from warm generation; warm-up shifts work |
| Driver loss/crash | Preserve logs and reproduction; WSL stability remains unresolved |

No generic instruction to enable INT4, bypass output normalization, force a
compatibility backend or enable experimental kernels is a supported remedy.
Do not claim a smaller prefill chunk fixes WSL device loss.
Metal/native GPU failures need real-platform evidence, not Docker emulation.

See [quickstart](quickstart.md), [API](API.md), [configuration](CONFIGURATION.md),
[fixture matrix](SUPPORTED_MODELS.md) and [security reporting](../SECURITY.md).

## Chat requests in 2.7.2

- **HTTP 400** (`unsupported_response_format`) means the requested output format is unavailable. Omit `response_format` or send `{"type":"text"}`. Validate structured output in your client.
- **HTTP 422** for an unsupported template names the construct. Use a [listed GGUF](SUPPORTED_MODELS.md) and a message history its template supports. For example, remove tool replies from Llama 3.2 3B history when the error names `tojson`.
- Requests take longer when another application is using most of the GPU. At 98% GPU utilization, requests took tens of seconds in our tests. A token embedding readback times out with HTTP 503 (`gpu_execution_failed`) only if the GPU does not respond within 30 seconds. The server stays up.
- Shimmy accepts `tools` but does not pass the list to the model. Tool calling is not implemented.
