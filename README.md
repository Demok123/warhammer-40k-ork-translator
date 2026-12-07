# 战锤40k兽人语翻译器

**中文** | [English](README.en.md)

中↔兽人语（Ork / 欧克蛮人）双向语义翻译工具。Rust + egui 桌面端 + CLI，零依赖单文件 exe，离线可用。

词典不是拍脑袋编的：152 词目来自《兽人语对照表》，再经 **GW40K 小说语料逆向**（3952 句清洗后兽人对白 / 97 本书命中：Warboss、Ghazghkull Thraka、Brutal Kunnin、Grotsnik、Skarsnik、Da Big Dakka 等 Black Library 原著）补入 34 个高频缺口词、40+ 社区黑话功能词与 21 条中文圈黑话整词映射（老大→Boss、搞哥→Gork、史古格→Squig…）。

![screenshot](docs/screenshot.png)

## 特性

- **双向翻译**：中文→兽人语（语义最长匹配，非音译）；兽人语→中文（逆向词典 + 短语匹配 gork and mork / big boss…）
- **三层对照**：中文｜English｜兽人语 逐词 chips + 整句三层展示（英文层为 best-effort gloss）
- **语法挖掘**：882 句 tier1 轻量句法分析 → 祈使句 / det-NP / 情态+动词 / 疑问 / 动+介 / SVO 骨架 六类模式库（GUI「语法」页）；中文虚词剥离表进引擎
- **语料示例**：「试试」chips 从语料库抽取（32 对人工蒸馏对齐句对，兽人语侧为原著 verbatim + 页码）；输出附相似语料例句检索
- **WAAAGH 覆盖率**：牙形能量条显示词典覆盖率，未收录词保留原文并标记（诚实失败，不幻觉）
- **四层兜底**：兽人语词典 → CC-CEDICT 派生兜底表（10.3 万词，含 9 千单字条目，任何汉字都有英文出口）→ 精选手工表覆盖 → 保留原文标记；实测段落级中文零泄漏；兽人语本质是带口音的英语，插英文比插中文字符自然
- **虚词剥离**：无意义虚词（的了会能跟从到用为给…）输出时直接删除，不产生噪声
- **无拼音**：社区明确否决音译输出；未收录词保留原文
- **CLI**：`ork-cli.exe --cli "文本" [--mode zh2ork|ork2zh] [--json]`

## 仓库结构

```
ork-rs/
  src/            Rust 源码（lib: lexicon+translate; bin: GUI+CLI）
  data/           lexicon_v2.json（内嵌词典）/ grammar_v1.json（语法挖掘产物）
  scripts/        build_lexicon.py / grammar_mine.py / sample_check.py（数据管线）
HANDOFF.md        开发日志与决策记录
lora-feasibility.md  「LoRA 替代词典」可行性论证
docs/             截图
```

## 构建

```powershell
cd ork-rs
cargo build --release   # 产物: target/release/ork-translator.exe (GUI) + ork-cli.exe
```

词典/语法数据管线（可选，改词典时用）：

```powershell
python scripts/build_lexicon.py   # 语料 + 旧表 -> lexicon_v2.json
python scripts/grammar_mine.py    # 语料句法挖掘 -> grammar_v1.json
python scripts/build_lexicon.py   # 合并语法产物进词典
```

自检钩子：`ORK_DEMO="我要吃东西"` 启动 GUI 预填并即译（截图/回归用）。

## 数据来源与致谢

- 战锤 40,000 / 兽人设定与小说：Games Workshop / Black Library（Warboss、Prophet of the Waaagh!、Brutal Kunnin、Grotsnik da Mad Dok、Skarsnik 等）
- 语言条目参考：Lexicanum「Ork Language」、萌娘百科「欧克蛮人」、vgover 阵营聚焦、B站 LEX 翻译、游侠网 Brazen 绿皮翻译、贴吧/NGA 社区用语、全战汉化
- 英文兜底数据：[CC-CEDICT](https://www.mdbg.net/chinese/dictionary?page=cc-cedict)（© MDBG，CC BY-SA 4.0）派生的简中→英首义表（`data/cedict_fb.json`，103,243 条）
- **例句版权说明**：词典例句与「试试」示例引自上述 Black Library 原著（附页码），仅用于翻译研究与评论，版权归 Games Workshop 所有；本项目不分发原著全文

## 版权与合规

- 本项目为**非商业粉丝作品**，与 Games Workshop 无关联、未获其背书；"Warhammer 40,000" 及相关设定与商标归 Games Workshop Limited 所有。
- 例句与「试试」示例为已出版 Black Library 原著的**短句引用**（单句、每条目 ≤2 句、全仓合计约 1 万字符），标注页码，仅用于语言评论与翻译研究，依据著作权法引用例外（fair use / fair dealing）。**本项目不分发任何小说全文、章节或段落级摘录**；语料全文与对照表源文件均不在仓库中。
- 引用内容集中于 `data/lexicon_v2.json` 的 `examples` 字段与 `grammar_v1.json` 的 `examples`，完全数据驱动，**可一键移除且不影响翻译引擎**；若 Games Workshop 或权利方要求移除任一引用，请提 Issue，将立即执行。
- 代码部分以 MIT 授权；GW 设定内容（名称、设定、引用文本）不在 MIT 授权范围内。

## License

MIT（见 LICENSE）。战锤 40,000 相关设定与商标归 Games Workshop Limited 所有。