# Warhammer 40k Ork Language Translator

[中文](README.md) | **English**

Bidirectional semantic translation between Chinese and Ork (Orky / Orcs, Warhammer 40,000).
Rust + egui desktop app plus CLI; zero-dependency single-file exe, fully offline.

The lexicon is not made up: 152 word entries come from a published Ork glossary table, then were
**reverse-engineered from a GW40K novel corpus** (3,952 cleaned Ork dialogue lines / 97 books hit:
*Warboss*, *Ghazghkull Thraka: Prophet of the Waaagh!*, *Brutal Kunnin*, *Grotsnik da Mad Dok*,
*Skarsnik*, *Da Big Dakka* and other Black Library originals). This added 34 high-frequency gap
words, 40+ community function words, and 21 whole-word mappings for Chinese fan slang
(老大→Boss, 搞哥→Gork, 史古格→Squig, …).

![screenshot](docs/screenshot.png)

## Features

- **Bidirectional translation**: Chinese→Ork (semantic longest-match, not transliteration);
  Ork→Chinese (reverse dictionary + phrase matching: gork and mork / big boss …)
- **Three-layer view**: 中文｜English｜Ork per-word chips plus whole-sentence three-layer display
  (English layer is a best-effort gloss)
- **Grammar mining**: lightweight syntax analysis over 882 tier-1 corpus lines → six pattern
  families (imperative / det-NP / modal+verb / question / verb+preposition / SVO skeleton),
  shown in the GUI "Grammar" page; a Chinese function-word stripping table feeds the engine
- **Corpus examples**: the "Try" chips are drawn from the corpus (32 manually distilled aligned
  pairs; the Ork side is verbatim from the originals with page numbers); the output pane also
  shows similar-corpus-example retrieval
- **WAAAGH coverage meter**: a tooth-shaped energy bar shows dictionary coverage; uncovered words
  are kept verbatim and marked (honest failure, no hallucination)
- **Four-tier fallback**: Ork dictionary → CC-CEDICT-derived fallback table (103k words incl. 9k
  single characters, so every Han character has an English exit) → hand-curated overrides → keep
  verbatim and mark; paragraph-level scans show zero Chinese leakage; Ork is essentially accented
  English, so an English word reads better than a stray Chinese character
- **Function-word stripping**: meaningless particles (的了会能跟从到用为给…) are deleted at output time
- **No pinyin**: the community explicitly rejected transliteration output; uncovered words stay as-is
- **CLI**: `ork-cli.exe --cli "text" [--mode zh2ork|ork2zh] [--json]`

## Repository layout

```
ork-rs/
  src/            Rust sources (lib: lexicon+translate; bins: GUI+CLI)
  data/           lexicon_v2.json (embedded dictionary) / grammar_v1.json (mined grammar)
  scripts/        build_lexicon.py / grammar_mine.py / sample_check.py (data pipeline)
HANDOFF.md          development log and decisions
lora-feasibility.md feasibility study: "replace the dictionary with a LoRA model?"
docs/             screenshot
```

## Build

```powershell
cd ork-rs
cargo build --release   # artifacts: target/release/ork-translator.exe (GUI) + ork-cli.exe
```

Optional data pipeline (when editing the lexicon):

```powershell
python scripts/build_lexicon.py   # corpus + old table -> lexicon_v2.json
python scripts/grammar_mine.py    # corpus syntax mining -> grammar_v1.json
python scripts/build_lexicon.py   # merge grammar artifacts into the lexicon
```

Self-test hook: launching the GUI with `ORK_DEMO="我要吃东西"` prefills the input and translates
immediately (used for screenshots and regression).

## Sources & attribution

- Warhammer 40,000 / Ork settings and novels: Games Workshop / Black Library (*Warboss*,
  *Prophet of the Waaagh!*, *Brutal Kunnin*, *Grotsnik da Mad Dok*, *Skarsnik*, etc.)
- Linguistic references: Lexicanum "Ork Language", Moegirlpedia "欧克蛮人", vgover faction
  feature, Bilibili LEX translations, Brazen's Ork translations (ali213), Tieba/NGA community
  usage, Total War汉化
- English fallback data: derived from [CC-CEDICT](https://www.mdbg.net/chinese/dictionary?page=cc-cedict)
  (© MDBG, CC BY-SA 4.0) — simplified-Chinese→English first-gloss table (`data/cedict_fb.json`, 103,243 entries)
- **Quotation copyright note**: dictionary examples and "Try" samples are quoted from the
  Black Library originals above (with page numbers) for translation research and commentary
  only; copyright remains with Games Workshop. This project does not distribute novel texts

## Copyright & Compliance

- This is a **non-commercial fan work**, not affiliated with or endorsed by Games Workshop.
  "Warhammer 40,000" and all related settings and trademarks are the property of
  Games Workshop Limited.
- Example sentences and "Try" samples are **short quotations** (single sentences, at most two
  per entry, ~10 KB in total across the repository) from published Black Library originals,
  with page numbers, used solely for linguistic commentary and translation research, relying on
  the quotation exception under copyright law (fair use / fair dealing). **No full novel text,
  chapter, or passage-level excerpts are distributed**; the source corpus and the original
  glossary spreadsheet are not included in this repository.
- Quoted content is confined to the `examples` field of `data/lexicon_v2.json` and `examples` of
  `grammar_v1.json` — fully data-driven and **removable in one step without affecting the
  translation engine**. If Games Workshop or any rights holder requests removal of a quotation,
  open an issue and it will be honored.
- The code is MIT-licensed; GW setting content (names, settings, quoted text) is not licensed
  under MIT.

## License

MIT (see LICENSE). Warhammer 40,000 and related settings/trademarks are the property of
Games Workshop Limited.