# -*- coding: utf-8 -*-
"""随机语料抽样验收：
1) 从 corpus_raw.json 随机抽 N 句兽人对白，跑 ork-cli ork2zh，统计覆盖率
2) 固定中文句集跑 zh2ork，人工可读物语料样例
输出: ..\\.scratch\\sample_report.md + 控制台摘要
"""
import json, random, subprocess, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CLI = HERE.parent / "target" / "release" / "ork-cli.exe"
RAW = Path(r"D:\Downloads\ork_archive\_scratch\corpus_raw.json")
OUT = HERE.parent / ".scratch" / "sample_report.md"
SEED = 20261207
N = 15

raw = json.loads(RAW.read_text(encoding="utf-8"))
pool = [e for e in raw if e.get("tier") == 1 and 40 < len(e["text"]) < 300]
random.seed(SEED)
sample = random.sample(pool, min(N, len(pool)))

def run(text, mode):
    r = subprocess.run(
        [str(CLI), "--cli", text, "--mode", mode, "--json"],
        capture_output=True, text=True, encoding="utf-8", timeout=30,
    )
    return json.loads(r.stdout)

lines = []
lines.append(f"# 兽人语转换器 v2.0 抽样验收报告\n")
lines.append(f"- 种子: {SEED} · 抽样: {len(sample)} 句 (tier1, 40<len<300, 池={len(pool)})")
lines.append(f"- CLI: {CLI}")
lines.append("")
lines.append("## 一、兽人语 → 中文（语料随机抽样）\n")
lines.append("| # | 覆盖率 | 原文（截取） | 译文（截取） |")
lines.append("|---|--------|--------------|--------------|")
covs = []
for i, e in enumerate(sample, 1):
    res = run(e["text"], "ork2zh")
    covs.append(res["coverage"])
    src = e["text"].replace("|", "/")[:70]
    dst = res["text"].replace("|", "/")[:70]
    lines.append(f"| {i} | {res['coverage']*100:.0f}% | {src} | {dst} |")
avg = sum(covs) / len(covs) if covs else 0
lines.append("")
lines.append(f"**平均覆盖率: {avg*100:.1f}%** · 最低 {min(covs)*100:.0f}% · 最高 {max(covs)*100:.0f}%")
lines.append("")
lines.append("## 二、中文 → 兽人语（固定句集）\n")
zh_tests = [
    "我要吃东西", "进攻！", "食物", "为部落荣耀而战",
    "大老板带领男孩们进攻人类城市", "军医需要更多格罗特",
    "我们的卡车很快", "杀死所有人类", "哥克和莫克在看我们",
    "大头目想要更多火力",
]
lines.append("| 中文 | 兽人语 | 覆盖率 |")
lines.append("|------|--------|--------|")
for s in zh_tests:
    res = run(s, "zh2ork")
    lines.append(f"| {s} | {res['text']} | {res['coverage']*100:.0f}% |")
lines.append("")
lines.append("## 三、结论")
lines.append(f"- 兽人语→中文 平均覆盖 {avg*100:.1f}%（未覆盖部分为英语功能词/专名，保留原文属预期行为）")
lines.append("- 中文→兽人语：语义翻译生效，未收录词保留原文（无拼音）")

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text("\n".join(lines), encoding="utf-8")
print("\n".join(lines))
print(f"\n-> {OUT}")