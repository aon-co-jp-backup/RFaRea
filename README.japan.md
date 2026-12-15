# RFaRea

Rust で FastAPI 風の入力検証、React 風のコンポーネント、Next.js 風のサーバー描画、Nest.js 風の依存性注入を組み合わせる試作です。RFastAPI と Reaxt は直接使用しません。4製品との完全互換性、性能、安全性は未検証です。

A Rust prototype combining FastAPI-style input validation, React-inspired components, Next.js-style server rendering and Nest.js-inspired dependency injection. It has no direct RFastAPI or Reaxt dependency. Full compatibility, performance and security remain unverified.

## 実行方式 / Runtime policy

サーバーは Hyper + Tokio、対話表示とオフラインは Rust WASM を既定とします。プレビューはループバック接続の静的ページに限定します。入力検証はアプリ内の処理です。open-cosmo とバージョンなし GraphQL の接続は未実装です。

Default to Hyper + Tokio for servers and Rust WASM for interactive or offline rendering. The preview serves one local page over loopback. Validation runs in process. Versionless GraphQL integration with open-cosmo is pending.

## 通信方針 / VersionLessAPI

内部と外部の REST API を禁止します。open-cosmo 経由の登録済み GraphQL 操作と単一の後方互換スキーマを前提とします。構造化データには [RJSON](https://github.com/aon-co-jp/RJSON) light を優先します。ローカルの HTML プレビューには API を設けていません。

No REST clients or endpoints, including third-party integrations. Plan for trusted GraphQL operations through open-cosmo and one backward-compatible schema. Prefer [RJSON](https://github.com/aon-co-jp/RJSON) light for structured data. The local HTML preview exposes no API.

## 技術選択 / Technology selection

Claude、ChatGPT、Gemini、DeepSeek で [AI.md](AI.md) を共通のプロジェクト指示として使用します。自動で読み込まれない場合は添付してください。AI は初回にまとめて選択を促します。指定がなければ用途別に選びます。以下は必要時の優先順位です。コンパイラやフレームワークの実行互換性は未検証です。

Use [AI.md](AI.md) with Claude, ChatGPT, Gemini and DeepSeek. Attach it to project instructions when automatic discovery is unavailable. The assistant requests one initial choice when appropriate. Use task defaults otherwise. The following fallback preferences are implemented as selection rules. Compiler and framework interoperability has yet to be tested.

- RHTML > HTML5
- RCSS > CSS3
- RTypeScript > TypeScript > RJavaScript > JavaScript
- RBootStrap > Bootstrap

## 検証 / Verification

```sh
rustup target add wasm32-unknown-unknown
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --locked --release --target wasm32-unknown-unknown
```
