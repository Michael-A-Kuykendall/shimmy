# Features and boundaries — Shimmy 2.7.1

A model is supported only if the engine admits it and its chat template produces the same token IDs as the reference renderer, token for token. The listed-template tests cover 15 cases across three models, six per Qwen3 model and three for Llama 3.2 3B.

- Local CLI/server with default Airframe 0.4.7 dense GPU engine.
- Checked GGUF metadata/tensor admission shared with ShimmyTok 0.8.5.
- Exact supported template/tokenizer preparation and request-isolated state.
- Selected OpenAI-compatible model listing, JSON chat/text completions and
  explicit chat SSE with usage/finish/stop accounting.
- Non-loopback API-key requirement and explicit browser-origin allowlists.
- Optional selected-model warm-up and scalar diagnostic timing.

Each statement has limits: see [API](API.md), [configuration](CONFIGURATION.md),
[templates](CHAT_TEMPLATES.md) and the [exact fixture matrix](SUPPORTED_MODELS.md).
Discovery and parser support do not certify an arbitrary model.
Management/tool placeholder routes are not a complete model service.

Not enabled/certified: Gemma2, MoE, MLA, recurrent/SSM/multimodal executors,
INT4 and experimental kernels. The released Airframe 0.4.6 passed 198/198 full-logit comparisons on Apple M1 (Virtual) / Paravirtual Metal for exact tested fixtures; **physical M4 and other unexecuted native GPU platforms remain NOT_RUN**. WSL device-loss issues remain open.
The fast profile is non-inference, and compatibility flags do not restore
removed engines.
