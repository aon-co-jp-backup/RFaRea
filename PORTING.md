# RFaRea 移植ガイド / Porting guide

## RGraphQL の移植と検証 / Porting and testing RGraphQL

`rfarea::cosmo::Gateway` は登録したフィールドをコールバックに振り分けます。RPoRea と異なり、独立したプロセス内の実装です。

`rfarea::cosmo::Gateway` dispatches registered fields to a callback. Its in-process implementation is independent of RPoRea.

以下のリポジトリを同じ親ディレクトリに配置し、`RFaRea` のルートで実行します。

Check out the following repositories as siblings and run the commands from `RFaRea`.

`RFaRea`

```sh
cargo test --locked
cargo run --locked --example gateway
cargo build --locked --release --target wasm32-unknown-unknown
```

移植時は旧関数と新しい入口で同じ Query と Mutation を比較します。Subscription の構文は新しい入口で検証します。同梱版の更新では `crates/rgraphql/SOURCE` の参照先とソースを照合してください。両方の保存処理で未定義変数や構文エラーを拒否し、ハッシュから旧文書を復元できることを確認します。

Compare query and mutation results through both APIs. Test subscription parsing through the new facade. For bundled builds, compare sources against `crates/rgraphql/SOURCE`. Verify rejection of undefined variables and syntax errors on both write paths and confirm retrieval by existing hashes.

パーサー比較は正常7例の操作数とフラグメント数、不正3例の拒否を対象とします。実行結果の完全一致や通信性能を保証する試験ではありません。

Parser comparison covers operation and fragment counts for seven valid inputs and rejection of three malformed inputs. It does not establish execution parity or throughput.

## 環境 / Environment

Rust 1.88 以上を基準に、依存が要求する安定版を使います。Windows x64 では MSVC のリンカーが必要です。初回ビルドでは Cargo と [RStd](https://github.com/aon-co-jp/RStd) への接続が必要です。open-cosmo の別途クローンは不要です。

Use stable Rust meeting all dependency requirements with 1.88 as the upstream minimum. Windows x64 needs the MSVC linker. First builds fetch Cargo dependencies and [RStd](https://github.com/aon-co-jp/RStd). The open-cosmo sources ship in this repository.

## ネイティブ / Native

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --manifest-path vendor/open-cosmo/Cargo.toml
cargo clippy --locked --all-targets -- -D warnings
cargo run --locked --example gateway
cargo build --locked --release
```

Rust からは `rfarea::cosmo::Gateway` を使用します。初期化時に SDL と操作を登録し、認可後に操作 ID を渡します。例は選択されたクエリを表示して終了します。外部サービスやポートは不要です。

Use `rfarea::cosmo::Gateway` from Rust. Register trusted SDL and operations during startup and dispatch IDs after authorization. The example prints the selected query and exits. No service or listening port is required.

## ブラウザー・モバイル / Browser and mobile

```sh
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
cargo tree --locked --target wasm32-unknown-unknown
```

`target/wasm32-unknown-unknown/release/rfarea.wasm` の `grid_cell(offset, index, columns)` は0始まりの位置を返します。入力不正やオーバーフロー時は -1 です。WASM 側はサーバー機能を含みません。Android・iOS のネイティブ移植ではソケット、スレッド、依存サイズを別途検証します。

The `grid_cell(offset, index, columns)` export in `target/wasm32-unknown-unknown/release/rfarea.wasm` returns a zero-based position or -1 on invalid input or overflow. WASM excludes the server. Native Android and iOS ports need independent socket, thread and dependency-size tests.

## 上流更新 / Updating upstream

### 日本語

1. [SOURCE](vendor/open-cosmo/SOURCE) のリビジョンを確認し、専用ブランチで3クレートと両ライセンスを更新します。
2. 縮小したワークスペース設定と両方の Cargo.lock を照合し、上記の試験を実行します。
3. 型名とフィールド名の削除、未登録操作の拒否、更新失敗時の履歴保持を確認します。サブグラフや Protobuf を配備する場合は事前に `wgc subgraph check` を実行します。

### English

1. Check the revision in [SOURCE](vendor/open-cosmo/SOURCE). Update the three crates and both licenses on a dedicated branch.
2. Review the reduced workspace manifest and both Cargo.lock files. Run the checks above.
3. Verify removal detection, unknown operation rejection and preserved history on failures. Require `wgc subgraph check` before deploying subgraph or Protobuf changes.

## 比較方法 / Comparing builds

```powershell
(cargo tree --locked --prefix none -e normal | ForEach-Object { ($_ -split ' ')[0] } | Sort-Object -Unique).Count
Get-Item target/wasm32-unknown-unknown/release/rfarea.wasm | Select-Object Length
```

同じツールチェーンとターゲットで比較します。未使用コードはリンク時に除去されるため、サーバーの性能判断には実際に操作を実行する負荷試験が必要です。

Compare revisions with the same toolchain and target. Linking can discard unused code. Measure server performance under actual operation traffic.

## 2026-12-16 / Compatibility checks / 互換性検証

Windows passed seven Rust tests and two Python binding tests. For Python set PYTHONPATH to python and RFAREA_LIB to the absolute path of the built shared library.

Windows で Rust 7件と Python バインディング2件が合格しました。Python では PYTHONPATH に python、RFAREA_LIB に生成した共有ライブラリの絶対パスを設定します。

~~~sh
cargo test --locked
cargo build --locked --no-default-features
python tests/test_bindings.py
~~~
