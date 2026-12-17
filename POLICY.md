# RFaRea — Development policy

## RGraphQL の互換性方針 / RGraphQL compatibility policy

`rfarea::cosmo::Gateway` は登録したフィールドをコールバックに振り分けます。RPoRea と異なり、独立したプロセス内の実装です。

`rfarea::cosmo::Gateway` dispatches registered fields to a callback. Its in-process implementation is independent of RPoRea.

内部・外部とも REST API を使用しません。VersionLessAPI では open-cosmo と登録済み GraphQL 操作を優先し、使用中のフィールドを維持します。廃止は利用実績を確認して段階的に行います。スキーマまたは Protobuf を配備する前に `wgc subgraph check` を実施します。

Do not use internal or external REST APIs. Use open-cosmo with trusted GraphQL operations under VersionLessAPI. Keep active fields compatible, check usage before retirement and run `wgc subgraph check` before deploying schema or Protobuf changes.

`RGraphQL::check` の上限は262144バイト、終端を含む16384トークン、深さ64、フラグメント64件です。登録時に一部の不正入力を除外できますが、正当な大規模文書も上限を超えれば拒否されます。移行前に既存操作を再検査します。認可・型検証・コスト制御は別途必須です。

`RGraphQL::check` limits input to 262144 bytes, 16384 tokens including EOF, depth 64 and 64 fragments. Preflight filters some invalid input but may reject legitimate large documents. Recheck existing operations before migration. Authorization, schema validation and cost controls remain necessary.

同梱は依存の固定に有効ですが、修正の取り込みが必要です。更新は専用ブランチで試験し、失敗時は直前の検証済み版を維持します。構造化データは RJSON を優先します。

Bundling pins dependencies but requires explicit updates. Test changes on a dedicated branch and retain the last verified revision on failure. Prefer RJSON for structured data.

## 2026-12-16 / Compatibility checks / 互換性検証

Keep render_text limited to HTML text nodes. Check grid_cell bounds across bindings.

render_text は HTML テキストノード専用です。各言語で grid_cell の範囲チェックを検証します。

~~~sh
cargo test --locked
cargo build --locked --no-default-features
python tests/test_bindings.py
~~~

## 2026-12-16 / Work paused / 作業停止時点の記録

Test text escaping and grid bounds independently of server features. Static markup checks do not cover events.

サーバー機能とは独立に文字列のエスケープとグリッドの境界値を検証します。静的マークアップの検査ではイベント処理は対象外です。

## 2026-12-16 / Verification on drive F / F ドライブでの再検証

Verify server and minimal builds separately.

サーバー構成と最小構成を分けて検証します。

## 2026-12-17 / Android device check

The device test exercised the Rust library and C ABI. It did not verify the Python extension on Android.

実機試験では Rust ライブラリと C ABI を検証しました。Android 上の Python 拡張は対象外です。

## Web runtime selection / Web実行方式

Dynamic, request-dependent pages run on the native server with Hyper + Tokio. Static output, client-side interactive rendering and offline work use Rust WASM. Serve static HTML first and activate WASM only for interactive components. Reaxt `RenderMode::Auto` selects SSR for pages without interaction markers, hydration for event-marked pages and islands for island-marked pages; explicit route settings take precedence. RPoRea and RFaRea use the same server/client split. RHTML, RCSS, RJavaScript, RTypeScript and RBootStrap remain runtime-neutral parsers or generators. No REST APIs.

動的でリクエストごとの情報を使うページは、ネイティブサーバー上のHyper + Tokioで実行します。静的出力、ブラウザーでの対話描画、オフライン処理にはRust WASMを使います。静的HTMLを先に返し、対話部品に限ってWASMを起動します。Reaxtの`RenderMode::Auto`は操作属性のないページではSSR、イベント属性があるページではHydration、Island属性があるページではIslandsを選びます。ルートでの明示設定を優先します。RPoReaとRFaReaも同じサーバー・クライアント分担を使います。RHTML、RCSS、RJavaScript、RTypeScript、RBootStrapは実行環境に依存しないパーサーまたは生成器として保ちます。REST APIは実装しません。

## RFaRea — acceptance criteria / 判定基準

An explicit runtime wins. Verify browser execution separately from selection tests.

実行環境の明示指定を優先します。選択ロジックとブラウザー上の実行は別々に検証します。

## RFaRea — design review / 設計審査

Check output capacity and UTF-8 byte lengths before copying. No direct Reaxt or RFastAPI dependency is required.

コピー前に出力容量と UTF-8 のバイト長を確認します。Reaxt や RFastAPI への直接依存は不要です。

Use one versionless Cosmo graph with trusted operations or generated ConnectRPC. No REST. Before subgraph or Protobuf deployment, run `wgc subgraph check` in CI. Deprecate fields and verify zero usage before removal.

通信には Cosmo の単一グラフと許可済み操作または生成した ConnectRPC を使い、REST と版別経路は設けません。サブグラフや Protobuf の配備前に CI で `wgc subgraph check` を実行します。項目は非推奨化し、利用ゼロを確認してから削除します。

Prefer safe slices. Document allocation bounds, alignment, initialized length, overlap and ownership before any unsafe access.

安全なスライスを優先し、unsafe 操作の前に確保範囲、整列、初期化済みの長さ、領域の重複、所有権を明記します。

## Open choice / 未決の選択肢

Automatic selection reduces configuration. Explicit placement makes performance predictable but needs ongoing review.

自動選択は設定を減らせます。明示指定は性能を予測しやすい反面、継続的な見直しが必要です。

Keep the current default until the trial in PORTING.md records benefits, costs and a rollback path. / PORTING.md の試行で利点、費用、戻し方を記録するまでは現行の既定値を維持します。
