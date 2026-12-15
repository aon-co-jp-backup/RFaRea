# RFaRea

Rust で FastAPI 風の入力検証、React 風のコンポーネント、Next.js 風のサーバー描画、Nest.js 風の依存性注入を組み合わせる試作です。RFastAPI と Reaxt は直接使用しません。4製品との完全互換性、性能、安全性は未検証です。

A Rust prototype combining FastAPI-style input validation, React-inspired components, Next.js-style server rendering and Nest.js-inspired dependency injection. It has no direct RFastAPI or Reaxt dependency. Full compatibility, performance and security remain unverified.

## 実行方式 / Runtime policy

サーバーは Hyper + Tokio、対話表示とオフラインは Rust WASM を既定とします。プレビューはループバック接続の静的ページに限定します。入力検証はアプリ内の処理です。ネイティブ版は open-cosmo の一部をプロセス内で利用します。

Default to Hyper + Tokio for servers and Rust WASM for interactive or offline rendering. The preview serves one local page over loopback. Validation runs in process. The native build uses selected open-cosmo components in process.

## 通信方針 / VersionLessAPI

内部と外部の REST API を禁止します。open-cosmo 経由の登録済み GraphQL 操作と単一の後方互換スキーマを前提とします。構造化データには [RJSON](https://github.com/aon-co-jp/RJSON) light を優先します。ローカルの HTML プレビューには API を設けていません。

No REST clients or endpoints, including third-party integrations. Plan for trusted GraphQL operations through open-cosmo and one backward-compatible schema. Prefer [RJSON](https://github.com/aon-co-jp/RJSON) light for structured data. The local HTML preview exposes no API.

## open-cosmo の同梱範囲 / Bundled open-cosmo components

[open-cosmo](https://github.com/aon-co-jp/open-cosmo/tree/1ba813a2ae9dbf1355e341e33db0599b1fc3f32a) のうち、下記の3クレートを [vendor/open-cosmo](vendor/open-cosmo) にソースで同梱しています。ネイティブ版の既定の依存です。WASM には含めません。REST 専用の単体ルーターは起動しません。

The native build includes three source crates from [open-cosmo](https://github.com/aon-co-jp/open-cosmo/tree/1ba813a2ae9dbf1355e341e33db0599b1fc3f32a) under [vendor/open-cosmo](vendor/open-cosmo). WASM excludes them. The standalone REST router is never launched.

| Crate | 実装範囲 | Current scope |
| --- | --- | --- |
| `open-runo-core` | 共有型とエラー | Shared types and errors |
| `open-runo-federation` | SDL から型名とフィールド名を抽出し、合成と削除検出を行う | Extract, merge and check type and field names for removals |
| `open-runo-schema-registry` | プロセス内でローカルの履歴を管理 | In-memory schema history for the local stage |

### 登録から実行まで / Registration and dispatch

#### 日本語

1. `Gateway::register` で信頼済み SDL を登録します。既存の型・フィールド名が消える更新は拒否し、旧状態を維持します。
2. `trust_query` で操作 ID、サービス、引数のないスカラー項目を結び付けます。この形に適合することは登録側で確認します。
3. `dispatch` は登録済み ID からサービスとクエリを選び、呼び出し側の関数に渡します。認証、権限確認、実際の通信は呼び出し側の責任です。

#### English

1. Register trusted SDL with `Gateway::register`. Removing previously known type or field names fails without replacing the previous state.
2. Use `trust_query` to bind an operation ID to a service and a no-argument scalar field. The registrant must verify this field shape.
3. `dispatch` gives the selected service and query to a callback for a registered ID. The caller handles authentication, authorization and transport.

```sh
cargo run --locked --example gateway
```

```text
calendar -> query { currentYear }
```

[実行例 / Example](examples/gateway.rs) · [統合試験 / Integration tests](tests/cosmo.rs) · [移植手順 / Porting](PORTING.md)

### 設計の再検討 / Design review

| 選択肢 / Option | メリット / Benefit | デメリット / Cost |
| --- | --- | --- |
| 現行のネイティブ標準同梱 / Native default | 同じ版をすぐ利用可能 / Ready to use at a fixed revision | ローカル専用アプリも依存をビルド / Local-only apps compile extra dependencies |
| 提案・Cargo 機能で切替 / Proposed Cargo feature | ソースを同梱しつつ用途別に依存を削減 / Keep bundled source and omit unused dependencies | 有効・無効の両方を要検証 / Test both configurations |
| 提案・別プロセス / Proposed standalone gateway | 複数アプリで運用を集約 / Centralize operations across apps | 通信・認証・障害対応が増加 / More transport, authentication and failure handling |

Windows x64 の比較では、通常依存の重複しないクレート名（自身を含む）は同梱前の `6a6b4fb` で24、同梱後で37でした。リリース版 WASM はどちらも403バイトです。サーバーの応答時間、メモリ、負荷耐性は未測定です。機能切替は未実装です。

On Windows x64, unique crate names in the normal dependency tree including the root rose from 24 at `6a6b4fb` to 37. Both release WASM files were 403 bytes. Server latency, memory use and throughput remain unmeasured. Feature selection is a proposal.

### 制約と次の検証 / Limits and next checks

戻り値の型、必須引数、null 許容性の変更は検出できません。履歴は終了時に失われます。完全な GraphQL 実行、永続化、分散クエリ計画、TypeScript・RTypeScript・Python・Mojo・RMojo の共通 SDK は未実装です。Rust の `Operation` による入力検証は独立した機能です。

Return types, required arguments and nullability changes are unchecked. History is lost at shutdown. Full GraphQL execution, persistence, distributed query planning and shared SDKs for TypeScript, RTypeScript, Python, Mojo and RMojo are pending. Rust `Operation` input validation is separate.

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
