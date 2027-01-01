# OpenAPI and interactive docs — Shimmy 2.7.2

A running server provides GET /openapi.json and GET /docs. Configured credentials
protect these routes just like inference; browser Origin checks also apply.
Use an authenticated client to retrieve the schema. A browser UI may need
explicit allowed-origin and credential handling.

The router and request/response implementation define actual behavior; schema
availability alone does not prove every external SDK feature is implemented.
Consult [API](API.md) and [OpenAI compatibility](OPENAI_COMPAT.md), especially
chat-only SSE, usage, typed errors and placeholder management/tool routes.

Model numerical/platform certification is separate from protocol documentation.
See [exact fixture scope](SUPPORTED_MODELS.md). No generated schema or UI
authorizes public publication.

## Chat requests in 2.7.2

- **HTTP 400** (`unsupported_response_format`) means the requested output format is unavailable. Omit `response_format` or send `{"type":"text"}`. Validate structured output in your client.
- **HTTP 422** for an unsupported template names the construct. Use a [listed GGUF](SUPPORTED_MODELS.md) and a message history its template supports. For example, remove tool replies from Llama 3.2 3B history when the error names `tojson`.
- Shimmy accepts `tools` but does not pass the list to the model. Tool calling is not implemented.
