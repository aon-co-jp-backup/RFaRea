# RFaRea — Claude / ChatGPT / Gemini / DeepSeek

開発開始時、技術の指定がなく対話可能なら一度だけまとめて質問する。
「自動選択で進めますか。それともサーバー、描画、マークアップ、スタイル、スクリプト、UI 部品の技術を指定しますか？」
既に指定済み、質問不要、非対話、回答なしの場合は作業を止めず下記を適用する。

At project start, if no stack is specified and interaction is welcome, ask once which technologies to use. Offer automatic selection and the choices below. Respect existing choices. Continue automatically when unanswered, noninteractive or asked to avoid questions.

- Server and SSR use Hyper + Tokio. Interactive rendering and offline work use Rust WASM. Select per task. Keep secrets server-side.
- Minimize markup, styles and script. When needed, prefer RHTML > HTML5, RCSS > CSS3, RTypeScript > TypeScript > RJavaScript > JavaScript, RBootStrap > Bootstrap. Accept explicit combinations. Verify tool availability and build compatibility first.
- Target FastAPI-style validation, React components, Next.js rendering and Nest.js modules. No direct RFastAPI or Reaxt dependencies.
- Use versionless trusted GraphQL operations via open-cosmo. Follow VersionLessAPI with a single backward-compatible schema. No REST clients or handlers, even for third parties. Prefer aon-co-jp/RJSON light for structured data. Verify performance and security before making claims.

## Working in RFaRea

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

`choose` defaults to Hyper + Tokio for server and dynamic tasks, and WASM for static pages, rendering and offline tasks. Test each default and an explicit override.

An explicit runtime wins. Verify browser execution separately from selection tests.

`choose` の既定値はサーバー処理と動的ページで Hyper + Tokio、静的ページ、描画、オフライン処理で WASM です。各既定値と明示指定を検証します。

実行環境の明示指定を優先します。選択ロジックとブラウザー上の実行は別々に検証します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Update README.md and README.japan.md together with identical commands and paths.

## RFaRea — proposal review / 設計案の確認

Check output capacity and UTF-8 byte lengths before copying. No direct Reaxt or RFastAPI dependency is required.

コピー前に出力容量と UTF-8 のバイト長を確認します。Reaxt や RFastAPI への直接依存は不要です。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](https://github.com/aon-co-jp/Reaxt/blob/main/HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm) · [RStd](https://github.com/aon-co-jp/RStd/blob/main/MEMORY.md)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Keep task defaults and compare overrides on slow networks and offline launches. Document each justified override.

タスク別の既定値を維持し、低速回線とオフライン起動で明示指定と比較して例外の根拠を残します。
