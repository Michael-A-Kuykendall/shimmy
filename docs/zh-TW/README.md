# Shimmy — 本機推論與 OpenAI 相容 API

**語言：** [English](../../README.md) · [简体中文](../zh-CN/README.md) · **繁體中文**

**Shimmy 2.7.2 · Airframe 0.4.8 · shimmyjinja 0.6.0**

Shimmy 是本機 GGUF 推論伺服器與命令列工具，使用 **Airframe 0.4.8** Rust/WGSL GPU 推論引擎。僅提供明確限定的 OpenAI 相容介面，而非完整 OpenAI API 替代品。

此版本修正 Qwen3 的對話範本。僅當引擎接受模型，且聊天範本產生的每個 token ID 都與參考渲染器一致時，才列為支援。測試涵蓋 Qwen3 0.6B、1.7B 各六例及 Llama 3.2 3B 三例。

## 安裝與執行

需要 Rust 工具鏈與適當 GPU 驅動：

```bash
cargo install shimmy --version 2.7.2 --locked
shimmy --version
shimmy --ctx 512 --kv-quant f32 serve --model-path /path/to/model.gguf --bind 127.0.0.1:11435
```

請使用[精確支援清單](../SUPPORTED_MODELS.md)中經驗證的 GGUF 模型。原生下載請參閱[安裝指引](../BINARY_INSTALL.md)，容器說明請參閱[版本化映像檔](../../README-DOCKER.md)。僅使用 `fast` 建置設定無法執行推論。

## 模型、精度及平台界限

在 WSL 下使用 NVIDIA RTX 4070 Laptop 進行的歷史測試未記錄圖形後端。目前該機器上的建置回報使用基於 D3D12 的 OpenGL。歷史測試針對特定檔案、量化、上下文與執行模式。完整 logits 與 FP32 參考值的最大絕對誤差上限為 0.1，RMS 上限為 0.03，貪婪解碼結果必須一致。

Shimmy 2.6.7 / Airframe 0.4.6 在 **Apple M1（Virtual）、Apple Paravirtual Metal、macOS 15.8.2** 完成 **198/198** 次完整 logits 數值比較；僅代表精確驗證的模型與設定，不代表所有 Apple GPU 均已認證。**實體 M4：NOT_RUN**。歷史 8K 間歇性停滯原因尚未查明，watchdog 清理問題仍待修復。

已驗證路徑限於 F32 KV 與參考核心。INT4/TurboShimmy、實驗核心及尚未啟用的 Gemma2、MoE、MLA、循環／狀態空間及多模態執行器不在此範圍。能解析模型中繼資料不等於模型推論已獲認證。亦不保證通用速度、穩定性或多 GPU 行為。

在 macOS 上或使用 OpenGL 後端時，Airframe 會將提示詞分塊處理，每塊最多 64 個 token。`SHIMMY_PREFILL_CHUNK` 可設定分塊大小，在這些平台上超過 64 的值會限制為 64。

其他應用程式占用大部分 GPU 資源時，請求會花更長時間。在 GPU 使用率為 98% 的測試中，請求耗時數十秒。讀取單一詞元的嵌入向量時，只有 GPU 在 30 秒內未回應，才會因讀取逾時傳回 HTTP 503（`gpu_execution_failed`）。伺服器仍在執行。

## HTTP 與安全性

支援指定範圍的模型清單、JSON 聊天／文字補全，以及**僅聊天**的 SSE。聊天預設回傳 JSON；不支援文字串流補全。Token 使用量、停止原因與錯誤語義參閱 [API](../API.md) 與[相容性](../OPENAI_COMPAT.md)文件。

不支援的 `response_format` 會回傳 HTTP 400。請省略該欄位或傳入 `{"type":"text"}`。HTTP 422 會指出範本中未實作的語法，請改用清單中的模型與相容的訊息記錄。伺服器接受 `tools` 但不傳給模型，尚未實作工具呼叫。

本機 loopback 連線可不設定金鑰；**非 loopback 綁定必須提供 `SHIMMY_API_KEY`**。瀏覽器來源另需設定 `SHIMMY_ALLOWED_ORIGINS`。遠端部署應搭配 TLS 與存取控制。參閱[快速開始](../quickstart.md)、[設定](../CONFIGURATION.md)和[安全政策](../../SECURITY.md)。

## 授權及依賴關係

Shimmy 採 Apache-2.0；Airframe 與 airframe-observe 採 MIT；ShimmyTok 採 MIT **OR** Apache-2.0。libfse 0.1.4 另有 [Apache-2.0 補充授權](https://github.com/Michael-A-Kuykendall/airframe/blob/8efb1e7a830b0822cfc5ac1b121e149948d5ffe3/crates/libfse/LICENSE-GRANT-0.1.4.md)，允許商業使用、修改與再散布；仍須遵守第三方授權及聲明。詳見[授權說明](../../LICENSING.md)。

## 文件與貢獻

[英文 README](../../README.md) · [變更記錄](../../CHANGELOG.md) · [路線圖](../../ROADMAP.md) · [認證規則](../CERTIFICATION.md) · [支援模型](../SUPPORTED_MODELS.md) · [疑難排解](../TROUBLESHOOTING.md) · [貢獻指南](../../CONTRIBUTING.md)。

英文技術合約為權威版本；本翻譯不擴大其驗證範圍。

完整細節請見英文：[Install and run](../../README.md#install-and-run) · [Correctness and support](../../README.md#correctness-and-support) · [Server contract](../../README.md#server-contract) · [Documentation](../../README.md#documentation) · [Support](../../README.md#support) · [License](../../README.md#license--philosophy)