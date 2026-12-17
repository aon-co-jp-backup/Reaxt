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
