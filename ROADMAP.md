# Shimmy roadmap

## Done in 2.7.0

- Fixed Qwen3 chat history rendering and added token-by-token template checks for the three listed models.
- Rejected unsupported response formats with HTTP 400 and named unsupported template constructs in HTTP 422 errors.
- Documented how the server handles tool lists and tool replies.

## Next release

Support for model files up to 8 GiB and protection against stalled requests have been built and smoke-tested. Neither feature ships in 2.7.0.

## Later work

- Tool calling has not started.
- Conversation reuse is in design.

See [supported models](docs/SUPPORTED_MODELS.md), [release process](RELEASE_PROCESS.md) and [v2 roadmap](docs/v2-roadmap.md).
