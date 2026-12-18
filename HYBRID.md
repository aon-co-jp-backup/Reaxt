# Hybrid rendering proposal / ハイブリッド描画設計案

## Current baseline / 現在の実装

Reaxt already has file routing and render modes in [src/lib.rs](src/lib.rs), dependency injection and guards in [src/backend.rs](src/backend.rs), and single-threaded Signals in [src/react/signals.rs](src/react/signals.rs). These are building blocks. The following integration is a proposal inspired by Next.js and Nuxt.js page conventions and Nest.js modules. It does not establish source compatibility or require React or Vue at runtime.

Reaxt にはファイルルートと描画モード、依存注入とガード、単一スレッド向け Signals が既にあります。以下は Next.js・Nuxt.js のページ規約と Nest.js のモジュール構成を参考にした統合案です。ソース互換を保証せず、実行時に React や Vue を必須としません。

## One page, three costs / ページの処理を3つに分ける

| Work / 処理 | Placement / 配置 | Evidence / 確認方法 |
| --- | --- | --- |
| Public help / 公開ヘルプ | Prebuilt HTML / 生成済み HTML | No WASM download / WASM 転送なし |
| Account summary / 利用者別集計 | Hyper + Tokio SSR | Two users get isolated results / 2ユーザーの結果が混在しない |
| Chart drag / グラフのドラッグ | WASM island with Signals / Signals を使う WASM 部品 | No per-frame RPC / フレームごとの RPC なし |

Preserve explicit route modes over Auto. Auto uses markup markers and cannot measure network lag. Consider `#[server]` and `#[island]` as future syntax only. Reject a client import of a server secret at build time. Keep full hydration available for event-marked pages. Compare startup bytes, p95 input-to-paint, dropped frames and request count with a slow connection and a low-end device. At 60 Hz a frame is about 16.7 ms. This is a measurement target.

明示したルート設定を Auto より優先します。Auto が見るのはマークアップの属性で、回線遅延は測りません。`#[server]` と `#[island]` は将来の構文候補です。サーバー秘密情報のクライアント側への取り込みはビルド時に拒否する設計とし、イベント属性を使うページでは全体の水和も残します。低速回線と低性能端末で初期転送量、入力から表示までの95パーセンタイル、フレーム落ち、通信回数を比較します。60 Hz の約16.7ミリ秒は計測の目安です。

## Data flow / データの流れ

1. Resolve a file route such as `users/[id].rs`. Bind a typed service through a module. Use request-local state and reject ambiguous route registrations. / ファイルルートを解決し、モジュール経由で型付きサービスを注入します。リクエストごとに状態を分離し、曖昧なルート登録は拒否します。
2. For same-origin sessions, evaluate Secure, HttpOnly cookies with an appropriate SameSite setting. Escape an allowlisted RJSON display model for its HTML context. Never hydrate credentials. / 同一オリジンのセッションでは Secure、HttpOnly、用途に合う SameSite を検討します。許可項目だけを含む RJSON を HTML の埋め込み位置に合わせてエスケープし、認証情報は渡しません。
3. Seed `create_signal` with a coordinate. Derive the label with `create_memo` and update the dependent view via `create_effect`. Use `batch` for linked changes. Retain existing Hooks compatibility while preferring Signals for new controls. / 座標を Signal に格納し、派生ラベルを計算して依存する表示だけを更新します。連動する変更はまとめます。既存の Hooks 互換性を維持し、新規部品は Signals を優先します。
4. On release submit a trusted GraphQL operation via Cosmo or a generated ConnectRPC call. Validate input, CSRF protection and authorization on the server. On rejection restore the confirmed coordinate. / 操作終了時に Cosmo の許可済み GraphQL 操作か生成した ConnectRPC を使います。サーバーで入力、CSRF 対策、認可を確認し、拒否時は確定済みの座標に戻します。

## Decisions to test / 比較して決める項目

For solo projects, start with file routes and one host. For teams, add explicit module exports, injected interfaces and guard tests. Compare RPoRea with a separate RFastAPI host for Python, Mojo or RMojo callers. Choose one owner per listener. Keep RFaRea independently buildable.

個人開発ではファイルルートと単一ホストから始めます。チームでは公開モジュール、注入するインターフェース、ガードの試験を明示します。Python、Mojo、RMojo 連携では RPoRea と RFastAPI の別構成を比較し、待ち受け先ごとに担当を1つに決めます。RFaRea は独立してビルド可能に保ちます。

Compare a Rust macro with a single-file `.rhtml` or `.rmojo` prototype, and scoped RCSS with build-time utilities. For HMR, time a style-only patch, a template edit and a Rust rebuild separately. Preserve state only for compatible changes. Compare file routes with module annotations before freezing precedence. Evaluate [Rnpm](https://github.com/aon-co-jp/Rnpm) ports and typed JS adapters against keyboard and browser tests.

Rust マクロと単一ファイル形式、スコープ付き RCSS とビルド時生成を比較します。HMR はスタイルだけの差し替え、テンプレート変更、Rust 再ビルドを分けて計測し、互換性がある変更だけ状態を保持します。ファイルルートとモジュール属性の優先順位は試作後に決めます。Rnpm 移植案と型付き JS 連携案はキーボード操作とブラウザー試験で評価します。

## References / 参考資料

[Next.js Server and Client Components](https://nextjs.org/docs/app/getting-started/server-and-client-components) · [Nuxt rendering modes](https://learn.nuxt.com/en/concepts/rendering-modes) · [Leptos islands](https://book.leptos.dev/islands.html) · [WunderGraph ConnectRPC](https://github.com/wundergraph/connectrpc-tutorial) · [OWASP sessions](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html) · [OWASP CSRF](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html)

## Open choice / 未決の選択肢

SSR minimizes startup work but a remote drag can lag. WASM islands keep input local at the cost of download and hydration.

SSR は初期処理が軽い一方、ドラッグのたびに通信すると遅れます。WASM Island は操作を端末内で処理できますが、転送と起動の負担が増えます。

**Trial proposal / 試行案**

Start with Auto and explicit overrides. Compare p95 input delay and startup bytes before moving a control to WASM.

Auto を基本に明示指定を残し、入力遅延の95パーセンタイルと初期転送量を比較して部品ごとに WASM 化を判断します。
