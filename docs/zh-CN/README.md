# Shimmy — 本地推理与 OpenAI 兼容 API

**语言：** [English](../../README.md) · **简体中文** · [繁體中文](../zh-TW/README.md)

**Shimmy 2.7.2 · Airframe 0.4.8 · shimmyjinja 0.6.0**

Shimmy 是本地 GGUF 推理服务器及命令行程序，由 **Airframe 0.4.8** 提供 Rust/WGSL GPU 推理引擎。只实现经过明确限定的 OpenAI 兼容接口，并非完整 OpenAI API 替代品。

此版本修复了 Qwen3 对话模板。只有引擎接纳模型，且聊天模板生成的每个 token ID 都与参考渲染器一致，才列为支持。测试覆盖 Qwen3 0.6B、1.7B 各六例和 Llama 3.2 3B 三例。

## 安装与运行

使用具备 Rust 工具链和 GPU 驱动的系统：

```bash
cargo install shimmy --version 2.7.2 --locked
shimmy --version
shimmy --ctx 512 --kv-quant f32 serve --model-path /path/to/model.gguf --bind 127.0.0.1:11435
```

请将模型路径替换为[准确支持列表](../SUPPORTED_MODELS.md)中经过验证的 GGUF 文件。原生下载见[安装指南](../BINARY_INSTALL.md)，容器说明见[版本化镜像](../../README-DOCKER.md)。仅进行 `fast` 构建不会提供推理功能。

## 模型、精度和平台范围

在 WSL 下使用 NVIDIA RTX 4070 Laptop 进行的历史测试未记录图形后端。目前该机器上的构建报告使用基于 D3D12 的 OpenGL。历史测试针对特定文件、量化、上下文和运行模式。完整 logits 与 FP32 参考值的最大绝对误差上限为 0.1，RMS 上限为 0.03，贪心解码结果必须一致。

Shimmy 2.6.7 / Airframe 0.4.6 在 **Apple M1（Virtual）、Apple Paravirtual Metal、macOS 15.8.2** 上完成 **198/198** 次完整 logits 数值比较；该结果适用于准确认证的模型与配置，不代表所有 Apple GPU 已认证。**实体 M4：NOT_RUN**。历史 8K 间歇性停顿原因未确定，watchdog 清理问题仍然存在。

只验证 F32 KV 与参考内核；INT4/TurboShimmy、实验性内核以及尚未实现的 Gemma2、MoE、MLA、循环/状态空间和多模态执行器均不属于已验证路径。能够解析某架构的元数据不等于该模型已通过推理认证。不存在通用速度、稳定性或多 GPU 保证。

在 macOS 上或使用 OpenGL 后端时，Airframe 将提示词分块处理，每块最多 64 个 token。`SHIMMY_PREFILL_CHUNK` 用于设置分块大小，在这些平台上超过 64 的值会被限制为 64。

其他应用占用大部分 GPU 资源时，请求耗时会增加。在 GPU 使用率为 98% 的测试中，请求耗时数十秒。读取单个词元的嵌入向量时，只有 GPU 在 30 秒内未响应，才会因读取超时返回 HTTP 503（`gpu_execution_failed`）。服务器仍在运行。

## HTTP、安全与操作语义

已验证接口包括限定范围内的模型列表、JSON 聊天/文本补全以及**仅聊天**的 SSE。聊天默认返回 JSON；文本流式响应不受支持。token 用量、停止原因和错误处理按[API 规范](../API.md)及[兼容性说明](../OPENAI_COMPAT.md)执行。

不支持的 `response_format` 会返回 HTTP 400。请省略该字段或传入 `{"type":"text"}`。HTTP 422 会指出模板中未实现的语法，请改用列表中的模型和兼容的消息历史。服务器接受 `tools` 但不传给模型，尚未实现工具调用。

本机 loopback 可不配置密钥；**非 loopback 地址必须设置 `SHIMMY_API_KEY`**。浏览器来源还需设置 `SHIMMY_ALLOWED_ORIGINS`。远程部署应采用 TLS 和网络访问控制。详情见[快速开始](../quickstart.md)、[配置](../CONFIGURATION.md)及[安全策略](../../SECURITY.md)。

## 许可与组成

Shimmy 使用 Apache-2.0；Airframe 与 airframe-observe 使用 MIT；ShimmyTok 使用 MIT **OR** Apache-2.0。libfse 0.1.4 另有明确的 [Apache-2.0 授权补充](https://github.com/Michael-A-Kuykendall/airframe/blob/8efb1e7a830b0822cfc5ac1b121e149948d5ffe3/crates/libfse/LICENSE-GRANT-0.1.4.md)，允许商业使用、修改和再分发，但第三方许可证与通知仍须保留。参阅[许可说明](../../LICENSING.md)。

## 文档与贡献

[英文 README](../../README.md) · [更新记录](../../CHANGELOG.md) · [路线图](../../ROADMAP.md) · [认证规则](../CERTIFICATION.md) · [模型范围](../SUPPORTED_MODELS.md) · [故障排查](../TROUBLESHOOTING.md) · [贡献指南](../../CONTRIBUTING.md)。

英文技术合同为权威版本；本文档不扩大其已验证范围。

完整细节见英文：[Install and run](../../README.md#install-and-run) · [Correctness and support](../../README.md#correctness-and-support) · [Server contract](../../README.md#server-contract) · [Documentation](../../README.md#documentation) · [Support](../../README.md#support) · [License](../../README.md#license--philosophy)