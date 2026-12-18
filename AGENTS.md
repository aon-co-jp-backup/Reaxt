# Reaxt — Codex / ChatGPT

## Working in Reaxt

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

Exercise `RenderMode::Auto` with plain HTML, an event marker and an island marker. Expect HTML alone, hydration and islands respectively.

Preserve explicit route modes and verify a single render per automatic selection.

`RenderMode::Auto` で通常の HTML、イベント属性、Island 属性を試し、順に HTML のみ、Hydration、Islands が選ばれることを確認します。

ルートの明示設定を維持し、自動選択時の描画が1回で済むことを確認します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Keep existing translations aligned. Ask before adding README.japan.md.

## Reaxt — proposal review / 設計案の確認

Count dependent effect runs and verify that an unrelated signal causes none.

依存する副作用の実行回数を数え、無関係な Signal では再実行されないことを確認します。

Check [PORTING.md](PORTING.md) and [POLICY.md](POLICY.md). Keep proposals separate from measured results. / 設計案と実測結果を区別します。 Maintain existing README translations together. / 既存の各言語版 README を同期します。

[Reaxt](HYBRID.md) · [Rnpm](https://github.com/aon-co-jp/Rnpm)

## Open choice / 未決の選択肢

Compare a single approach with a hybrid and selective reuse. Explain the added maintenance cost for solo and team projects. Keep the following trial provisional. / 単独採用、併用、長所だけを取り入れる案を比較し、個人・チーム別に保守負担を示します。以下は未決の試行案です。

Start with Auto and explicit overrides. Compare p95 input delay and startup bytes before moving a control to WASM.

Auto を基本に明示指定を残し、入力遅延の95パーセンタイルと初期転送量を比較して部品ごとに WASM 化を判断します。

## VersionLessAPI / 互換性

Before changing public types, schemas, routes or RPC methods, check POLICY.md and PORTING.md. Add optional contracts first, keep existing clients working, and record deprecation and usage checks. Do not add REST or a versioned URL. Existing versioned names remain compatibility surface until a safe, measured migration is complete.

公開型、スキーマ、経路、RPC メソッドを変更する前に POLICY.md と PORTING.md を確認します。先に任意の契約を追加し、既存クライアントを維持し、非推奨化と利用状況の確認を記録します。REST と版付き URL は追加しません。既存の版付き名称は安全性と利用状況を確認した段階移行が完了するまで互換面として保ちます。

## Hybrid stack roles / Runtime placement

The target ecosystem is composable, with one owner for each server listener. Reaxt owns typed UI composition and per-page rendering policy. RPoem owns the Hyper + Tokio application server and can embed open-cosmo components. RPoRea composes RPoem with Reaxt. RFastAPI provides Python-facing FastAPI-style APIs with Rust-backed components and may integrate through a supported RPoem/Connect or FFI adapter. RFaRea is a separately buildable Hyper + Tokio and WASM layer with selected open-cosmo components embedded. These are integration targets, not a requirement to link every project into every binary.

For a page, prefer prebuilt static HTML when content is public and stable. Use Hyper + Tokio for request-specific data, authorization and secrets. Use JavaScript modules for ordinary browser interaction. Select Rust WASM only for offline tasks or explicitly identified high-frequency interactions. Keep pointer movement, animation and other frame-sensitive work local; send committed state through trusted GraphQL operations or generated ConnectRPC/gRPC. Never send a network request for each animation frame. The 60 FPS goal corresponds to about 16.7 ms per frame and must be measured on representative devices; it is not a framework guarantee.

RGraphQL provides Rust-side parsing and checks; open-cosmo owns federated schemas, trusted operations, schema governance and gateway routing. Parser checks alone do not establish schema validity or authorization. RHTML, RCSS, RJavaScript, RTypeScript, RJSON and RBootStrap may be used alongside standard counterparts when their compiler and adapter exist. Browser delivery still uses compatible HTML, CSS, JavaScript modules and WASM glue; arbitrary JavaScript is not assumed to compile to WASM. Prefer Signals for fine-grained state and retain existing Hooks APIs for compatibility. Rnpm ports are selective; audited JavaScript wrappers remain an option for browser-only packages. A Tauri v2-shaped invoke bridge is included, but it does not import or run Tauri; the host supplies an allowlisted IPC/RPC transport. Do not add REST APIs.

## ハイブリッド構成の役割 / 実行配置

目標は各層を組み合わせ、サーバーの待ち受け担当を1つにする構成です。Reaxt は型付き UI の構成とページごとの描画方針、RPoem は Hyper + Tokio のアプリケーションサーバーと open-cosmo 部品の同梱、RPoRea は RPoem と Reaxt の統合を担当します。RFastAPI は Python から使う FastAPI 風 API と Rust 実装部品を提供し、対応する RPoem/Connect または FFI アダプター経由で連携します。RFaRea は Hyper + Tokio と WASM、選択した open-cosmo 部品を持つ独立ビルド可能な層です。これは連携目標であり、全製品をすべてのバイナリーにリンクする要件ではありません。

公開され安定した内容には事前生成した静的 HTML を優先します。リクエストごとのデータ、認可、秘密情報には Hyper + Tokio を使います。通常のブラウザー操作には JavaScript モジュールを使い、Rust WASM はオフライン処理または明確に識別した高頻度操作に限ります。ポインター移動、アニメーションなどフレーム時間に敏感な処理は端末内で行い、確定した状態だけを許可済み GraphQL 操作または生成済み ConnectRPC/gRPC で送ります。アニメーションの各フレームで通信しません。60 FPS は1フレーム約16.7ミリ秒を目安に実機で測る目標であり、フレームワークの保証値ではありません。

RGraphQL は Rust 側の構文解析と検査を担い、open-cosmo はフェデレーションスキーマ、許可済み操作、スキーマ管理、ゲートウェイルーティングを担います。構文検査だけではスキーマ妥当性や認可を保証しません。RHTML、RCSS、RJavaScript、RTypeScript、RJSON、RBootStrap は対応するコンパイラーとアダプターがある場合に標準技術と併用します。ブラウザーには互換性のある HTML、CSS、JavaScript モジュール、WASM glue を配信し、任意の JavaScript が WASM に変換できるとは想定しません。細粒度の状態管理には Signals を優先し、既存 Hooks API は互換性のため維持します。Rnpm の移植は選択的に進め、ブラウザー専用ライブラリーには監査済み JavaScript ラッパーも選択肢として残します。Tauri v2 と同じ invoke 呼び出し形のブリッジを含みますが、Tauri 自体は使いません。ホストが許可リスト付きの IPC/RPC transport を注入します。REST API は追加しません。

## Tauri v2-compatible invoke surface

This implements the Tauri v2-shaped invoke(command, args) call contract without importing, linking or running Tauri v2. The browser module createTauriV2Compat(allowlist, transport) validates an explicit command allowlist and forwards calls to a host-supplied IPC or ConnectRPC transport. It never reads Tauri globals. RFaRea provides TauriV2Commands for registering Rust handlers, listing the allowlist and dispatching bounded JSON argument text. The host owns the transport, parsing, authorization and command registration.

Example:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const compat = createTauriV2Compat(["save_draft"], transport);
await compat.invoke("save_draft", { id: "draft-42" });
~~~

This is API-shape compatibility only. A browser without an injected host transport gets an explicit error; use the app's registered GraphQL or ConnectRPC transport where needed. Test with node --test tests/tauri.test.mjs and, in RFaRea, cargo test --lib tauri_compat::tests.

## Tauri v2互換の invoke 呼び出し面

Tauri v2 と同じ invoke(command, args) の呼び出し契約を実装します。Tauri v2 を import、リンク、起動しません。ブラウザーモジュール createTauriV2Compat(allowlist, transport) は明示的なコマンド許可リストを検証し、ホストから渡された IPC または ConnectRPC transport へ呼び出しを転送します。Tauri のグローバル変数は参照しません。RFaRea の TauriV2Commands は Rust ハンドラーの登録、許可リストの取得、サイズ制限付き JSON 引数テキストの振り分けを行います。transport、パース、認可、コマンド登録はホスト側が担当します。

例:

~~~js
import { createTauriV2Compat } from "/_adaptive/tauri.mjs";
const compat = createTauriV2Compat(["save_draft"], transport);
await compat.invoke("save_draft", { id: "draft-42" });
~~~

これは API の呼び出し形だけの互換性です。ホスト transport が注入されていないブラウザーでは明示的なエラーになります。必要に応じてアプリに登録した GraphQL または ConnectRPC transport を使います。試験は node --test tests/tauri.test.mjs、RFaRea では cargo test --lib tauri_compat::tests も実行します。

## Tauri-shaped commands on a regular web host

`createReaxtConnectTransport(routes, options)` lets `createTauriV2Compat` run in an ordinary browser served from a VPS. It maps each allowed command to an explicitly registered Reaxt Connect-style unary method and uses same-origin `fetch`, cookies, JSON, and the `x-reaxt: 1` CSRF header. It does not use Tauri or create a REST API. The VPS host must register each mapped method and enforce authentication and authorization; the browser allowlist is not a security boundary. The default base URL is the current origin. A path prefix can be supplied with `baseUrl`.

~~~js
import { createReaxtConnectTransport, createTauriV2Compat } from "/_adaptive/tauri.mjs";
const routes = { saveDraft: { service: "drafts.DraftService", method: "Save" } };
const transport = createReaxtConnectTransport(routes);
const commands = createTauriV2Compat(Object.keys(routes), transport);
await commands.invoke("saveDraft", { id: "draft-42" });
~~~

RFaRea's `serve_adaptive` remains a loopback preview server. For public VPS hosting, mount the Reaxt app with the production RPoem host and register the mapped Connect-style methods there. This adapter is usable from a normal web page, but does not expose Tauri Rust commands by itself.
## 通常の Web ホストで使う Tauri 互換コマンド

`createReaxtConnectTransport(routes, options)` を使うと、VPS から配信する通常のブラウザーでも `createTauriV2Compat` を利用できます。許可した各コマンドを明示的に登録済みの Reaxt Connect 形式の単項メソッドに対応付け、同一オリジンの `fetch`、Cookie、JSON、CSRF 用 `x-reaxt: 1` ヘッダーで呼び出します。Tauri は使わず、REST API も作りません。VPS 側では対応するメソッドを登録し、認証・認可を実施してください。ブラウザー内の許可リストはセキュリティ境界ではありません。既定の接続先は現在のオリジンで、`baseUrl` にパス接頭辞を指定できます。

~~~js
import { createReaxtConnectTransport, createTauriV2Compat } from "/_adaptive/tauri.mjs";
const routes = { saveDraft: { service: "drafts.DraftService", method: "Save" } };
const transport = createReaxtConnectTransport(routes);
const commands = createTauriV2Compat(Object.keys(routes), transport);
await commands.invoke("saveDraft", { id: "draft-42" });
~~~

RFaRea の `serve_adaptive` はループバック専用のプレビューサーバーです。VPS で公開する場合は、本番用 RPoem ホストに Reaxt アプリをマウントし、対応する Connect 形式のメソッドをそこで登録します。このアダプターは通常の Web ページから利用できますが、それだけで Tauri の Rust コマンドを公開するものではありません。