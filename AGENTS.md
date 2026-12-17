# Reaxt — Codex / ChatGPT

## Working in Reaxt

Read [POLICY.md](POLICY.md) and the relevant section of [PORTING.md](PORTING.md). Treat historical handoff messages as context.

Exercise `RenderMode::Auto` with plain HTML, an event marker and an island marker. Expect HTML alone, hydration and islands respectively.

Preserve explicit route modes and verify a single render per automatic selection.

`RenderMode::Auto` で通常の HTML、イベント属性、Island 属性を試し、順に HTML のみ、Hydration、Islands が選ばれることを確認します。

ルートの明示設定を維持し、自動選択時の描画が1回で済むことを確認します。

Keep API changes backward compatible and versionless. Do not introduce REST. Report checks run and checks skipped. Keep existing translations aligned. Ask before adding README.japan.md.
