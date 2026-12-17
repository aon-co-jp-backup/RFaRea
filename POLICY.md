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
