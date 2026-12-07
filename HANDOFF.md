# 兽人语转换器 v2.0（Rust 重写）— HANDOFF

## 状态：已完成并验收（2026-12-07）

基于 session-dd1cb8c6 交付的 GW40K 小说语料，逆向完善词典，用 Rust + egui 重写翻译器与 UI。

## 交付物

| 文件 | 说明 |
|------|------|
| `ork-rs/dist/兽人语转换器.exe` | GUI 主程序（3.6 MB，windows 子系统，双击即用） |
| `ork-rs/dist/ork-cli.exe` | CLI（0.3 MB）：`--cli "文本" [--mode zh2ork\|ork2zh] [--json]` |
| `ork-rs/data/lexicon_v2.json` | 增强词典（内嵌进 exe）：152 词 / 150 中→兽 / 202 反向 / 52 符文 / 59 词带语料例句 |
| `ork-rs/scripts/build_lexicon.py` | 词典生成脚本（语料逆向 + 人工释义 + 功能词补充） |
| `ork-rs/scripts/sample_check.py` | 随机语料抽样验收脚本（种子 20261207，15 句） |
| `.scratch/gui_final.png` | 最终 GUI 截图 |
| `.scratch/sample_report.md` | 抽样验收报告 |

## 关键决策

1. **语料来源**：`D:\Downloads\ork_archive\_scratch\corpus_raw.json`（3952 句清洗后对白 / 97 本书命中）。
   逆向发现 34 个旧词典未覆盖词（grot/squig/humie/waaagh/choppa/dakka… 总频 5163），
   全部补入：中文释义人工核定 + 语料例句自动抽取（每词 ≤2 句）。
2. **另补 40+ 兽人语功能词**（da/dis/wot/ya/dey/iz/woz…）进反向词典，提升 ork2zh 覆盖。
3. **无拼音**：未收录词保留原文并标记（用户此前明确否决音译）。
4. **引擎**：中文→兽人语＝语义最长匹配 + 英文词干还原（移植旧 ork_core.py 逻辑）；
   兽人语→中文＝逆向词典 + 短语匹配（gork and mork / big boss / big mek）。
5. **UI 设计**（frontend-design skill 流程）：橄榄铁黑底 + 兽人绿主 accent + 锈橙/牙黄副 accent；
   Impact 标题（CJK 回退雅黑）；唯一记忆点＝牙形 WAAAGH 覆盖率条；铆钉只上顶板；单一主按钮。
6. **踩坑记录**：
   - egui 0.31：`Margin::same` 收 i8、`Rounding`→`CornerRadius`(u8)、`FontFamily::Name` 收 `Arc<str>`、
     `App` creator 返回 `Result`、`Visuals` 无 `window_rounding`。
   - egui-winit 会按 OS 主题覆盖视觉 → 必须每帧在 `update()` 重施主题。
   - tokenize 遇空白曾产生空 token 死循环（80GB 分配崩溃）→ 空白仅作分隔符跳过。
   - bin target 内 `crate::` 指 bin 自身 → lib 模块须用 `ork_translator::`。
   - 截图需 `SetProcessDpiAwarenessContext(PER_MONITOR_AWARE_V2)`，否则 150% DPI 下坐标虚拟化截不全。

## 验收结果

- zh2ork 固定句集：50–100% 覆盖（"我要吃东西"→Gob Naz Gob Squig 等 10 句全过）。
- ork2zh 随机抽样 15 句：平均覆盖 12.6%（叙述句兽人词密度低属预期；兽人词本身全部命中）。
- GUI 截图确认布局/主题/交互元素正常。

## v2.1 增补：中文战锤圈黑话（2026-12-07）

用户反馈"老大不应被拆开逐字翻译"。搜索中文圈用语后新增 21 条整词映射（CN_SLANG，
优先级最高）：老大→Boss、大只佬→Big Boss、战争头目/战争首领/大头目→Warboss、
绿皮/欧克→Ork、搞哥→Gork、毛哥→Mork、小子→Boyz、屁精/格罗特→Grot、
史古格→Squig、大砍刀→Choppa、战斗卡车→Trukk、技术小子→Mek、绿潮→Waaagh、头头→Nob。
来源：萌娘百科"欧克蛮人"、vgover 阵营聚焦、B站 LEX 翻译、游侠网 Brazen 绿皮翻译、
贴吧/NGA 社区用语、全战汉化。ch2ork 150→172 条。
验证：`老大→Boss`、`史古格和屁精→Squig Ug Grot`、`技术小子造了一辆战斗卡车→Mek 造了 1 辆 Trukk`。

## v2.2 增补：语法挖掘 + 三层对照 + 语料示例（2026-12-07 下午）

用户工作流（例句为核心 / 结构探测 / 路径A少样本微调 / 路径B ICL）落地情况：
1. **语法挖掘** `scripts/grammar_mine.py`：882 句 tier1 轻量句法分析 → 6 类模式
   （祈使句15 / det-NP 88 / 情态+动词106 / 疑问32 / 动+介40 / SVO骨架214）+ 高频NP/SVO 表；
   中文虚词剥离表（的了们是在…32 字）进引擎：翻译时剥离（Ork 语法无对应虚词）。
   GUI 新增「语法」页展示模式库。
2. **三层对照 中文-英文-兽人语**：输出面板三行 + 逐词 chips 中插英文 gloss
   （zh2en 平行 gloss 优先，en_lookup 兜底，best-effort 标注）。
3. **语料示例**：「试试」chips 改为从语料库抽取——zh2ork 用 32 对人工蒸馏对齐句对
   （兽人语侧 verbatim 语料原句 + 页码），ork2zh 用自动抽样语料原句；「换一批」循环；
   输出面板另加「相似语料例句」检索（内容词交集打分，路径B"小抄"的离线实现）。
4. **自检钩子** `ORK_DEMO="文本"` 环境变量：预填输入并立即翻译（截图/回归用）。
5. **ALF-T5 评估**：包真实存在（PyPI alf-t5，T5+LoRA，45 例句学一门语言）。
   结论：路径A 可行但属研究轨——T5 系需 mT5/ByT5 多语底座才吃中文侧，且无法内嵌进
   3.6MB 离线 exe；种子例句库（32 对）已达其宣称量级，可作为未来实验输入。
   路径B（检索+直接提示）已以离线检索形式内置；完整 ICL 基线可另用 DSH 大模型跑。

## v2.3 增补：英文兜底层 + 虚词直删（2026-12-07 晚）

用户反馈"语料抽出的还会泄露中文"并提议英文兜底。落地三层兜底：
1. 兽人语词典（ch2ork/zh_map）→ 2. 通用中→英兜底表 FALLBACK_EN（~140 高频词，
   build_lexicon.py 内嵌，写进 lexicon_v2.json 的 fallback_en）→ 3. 保留原文标记 Missing。
虚词剥离表扩至 53 字（+会能该须需地得跟同向从到用为给者）：无意义虚词输出时直删，
不走兜底（避免英文介词噪声）。否定词(不/没)与代词不剥（剥掉改句意；不→Naa 走词典）。
GUI chips 新增锈橙色"英文兜底"类 + 图例。验证：
`我们会赢的→Waa win`、`什么时候进攻→Wot time Rukk`、`因为大头目很勇敢→because Warboss brave`、
`带领男孩们进攻城市的时候→lead Boyz Rukk Dur time`。

## v2.4 PoC 结论：Haidass-Translate-143M 不集成（2026-12-07）

用户提议"删虚词后内置 Haidass-Translate-143M 兜底"。PoC 实测（GGUF Q8_0，179.5 MB，
umeiko repack）：
- ollama 0.40 导入：词级/句级全坏（`1.` / 空 / `1. brave`）
- llama.cpp b12919 llama-server（GPU 4090，原生 chat template，用户既有 D:\llama 部署）：
  词级与模型卡官方例句同样退化（空 / `…` / `▪`），延迟极好（5–90 ms）但输出不可用
- 模型卡自身成绩基于 transformers + bf16 safetensors + 官方 chat_template；
  失败面在 **GGUF 分发路径**（repack 或模板适配），非权重本身
判定：**不集成**。180 MB 换 garbage 输出不成立；维持三层兜底（词典→精选EN表→保留原文），
零依赖、0 ms、确定性。若日后重试：先验证 bf16 safetensors + transformers 路径，
或换 llama.cpp 版本/其他量化；GGUF 路径跑通前不写进 exe。
PoC 残留：`ork-rs/.scratch/models/haidass-143m-q8_0.gguf`（179.5 MB，git 忽略）、
`scripts/poc_haidass.py`、`.scratch/poc_*.json`。

## v2.5 CC-CEDICT 兜底扩表：段落级零中文泄漏（2026-12-07）

用户要求"扩 en 表，保证大部分情况下无论如何不泄露中文"。
- 数据：MDBG CC-CEDICT（CC BY-SA 4.0）125,557 行 → 解析取简体列头词、首义、去姓氏优先 →
  `data/cedict_fb.json` 103,243 条（9,152 单字）。单字条目=任何汉字的英文出口。
- 引擎顺序改为：tier1 词典 → fb 多字(≥2) → 单字虚词剥离 → fb 单字 → Missing。
  多字词优先于虚词剥离（修"会议"被"会"拆坏）；单字虚词仍剥（"我们会赢的"→Waa win）。
  注意 tier1 表映射优先于剥离：的→Og、和→Ug 是用户旧表语义，保留。
- 验证：5 段落（含 赑屃/踟蹰/把握 等生僻词）汉字泄漏 = 0。
- 代价：exe 3.6→7.2 MB；确定性、0 依赖不变。
- 解析坑：CEDICT 行格式 `繁 简 [pinyin] /gloss/`，首版误按"繁==简"过滤丢 8 万词；
  姓氏释义（surname X）延后到无其他释义时兜底。

## 后续可做

- 中文助词"们/了/的"等虚词未映射（保留原文属预期）；可考虑引擎级 plural-z 后缀处理。
- 词典浏览页加"按语料频次排序"。
- ork2zh 对英语功能词（the/is/was…）可选加一层低优先映射。
- 把 `兽人语对照表_v2.xlsx` 与语料报告归档进 `D:\Downloads\ork_archive\`。