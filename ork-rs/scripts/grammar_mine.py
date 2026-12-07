# -*- coding: utf-8 -*-
"""语料语法挖掘：对 3952 句兽人语英文做轻量句法分析，产出：
  1. 句式模式库（祈使句 / det-NP / 情态+动词 / 疑问句 / 动词+介词搭配 / 主谓宾三元组）
  2. 中文虚词剥离表 + 中文指示词映射（引擎级语法规则）
  3. 试试示例池（zh2ork 人工对齐语料原句；ork2zh 自动抽样语料原句）
输出: data/grammar_v1.json（由 build_lexicon.py 合并进 lexicon_v2.json）
"""
import json, re, random
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
RAW = Path(r"D:\Downloads\ork_archive\_scratch\corpus_raw.json")
LEX = HERE.parent / "data" / "lexicon_v2.json"
OUT = HERE.parent / "data" / "grammar_v1.json"

raw = json.loads(RAW.read_text(encoding="utf-8"))
lex = json.loads(LEX.read_text(encoding="utf-8"))

texts = []
for e in raw:
    t = e["text"].strip().strip('"“”‘’\'- ').strip()
    if e.get("tier") == 1 and 8 < len(t) < 200:
        texts.append((t, e.get("page"), e.get("speaker")))

ork_terms = {w["ork"].lower() for w in lex["words"]}
# 动词提示表（兽人语/英语动词，用于主谓宾骨架）
VERBS = {"snik", "krump", "stomp", "zap", "waaagh", "git", "chop", "kill", "take",
         "go", "come", "get", "make", "find", "look", "move", "shoot", "stab",
         "hit", "break", "build", "fix", "lead", "follow", "run", "fight", "die"}
DET = {"da", "dis", "dose", "dat", "uvver", "anuvver", "da"}

def toks(t):
    return [w.lower().strip(".,!?;:'’\"-") for w in t.split()]

patterns = []
# P1 祈使句：句首为动词
imp = [(t, p) for t, p, s in texts if toks(t) and toks(t)[0] in VERBS]
patterns.append({
    "id": "imperative", "name": "祈使句（动词开头）",
    "form": "V + NP  —— 兽人语最常见句式",
    "count": len(imp),
    "examples": [t for t, p in imp[:3]],
})
# P2 限定词+名词短语
np_c = Counter()
np_ex = {}
for t, p, s in texts:
    tk = toks(t)
    for i in range(len(tk) - 1):
        if tk[i] in DET and tk[i + 1] in ork_terms:
            key = f"{tk[i]} {tk[i+1]}"
            np_c[key] += 1
            np_ex.setdefault(key, t)
top_nps = [
    {"np": k, "count": c, "example": np_ex[k]}
    for k, c in np_c.most_common(15)
]
patterns.append({
    "id": "det_np", "name": "限定词名词短语",
    "form": "da/dis/dose + 兽人名词  —— 主语骨架",
    "count": sum(np_c.values()),
    "examples": [f"{k}  e.g. {np_ex[k][:60]}" for k, _ in np_c.most_common(3)],
})
# P3 情态+动词
mod_c = Counter()
for t, p, s in texts:
    tk = toks(t)
    for i in range(len(tk) - 1):
        if tk[i] in ("gotta", "hafta", "wanna", "gonna", "must", "should", "wot"):
            mod_c[f"{tk[i]} + {tk[i+1]}"] += 1
patterns.append({
    "id": "modal_verb", "name": "情态缩写+动词",
    "form": "gotta/hafta/wanna/gonna + V",
    "count": sum(mod_c.values()),
    "examples": [f"{k} ×{c}" for k, c in mod_c.most_common(4)],
})
# P4 疑问句
q_c = Counter()
q_ex = []
for t, p, s in texts:
    tk = toks(t)
    if tk and tk[0] in ("wot", "wher", "who", "why", "how", "ain't", "is", "does", "do", "wotcha"):
        q_c[tk[0]] += 1
        if len(q_ex) < 3:
            q_ex.append(t)
patterns.append({
    "id": "question", "name": "疑问句（兽人语疑问词开头）",
    "form": "wot/wher/who/… + 句子",
    "count": sum(q_c.values()),
    "examples": q_ex,
})
# P5 动词+介词搭配
vp_c = Counter()
PREP = {"wiv", "wid", "for", "to", "froo", "out", "up", "down", "in", "on", "aboot"}
for t, p, s in texts:
    tk = toks(t)
    for i in range(len(tk) - 1):
        if tk[i] in VERBS and tk[i + 1] in PREP:
            vp_c[f"{tk[i]} {tk[i+1]}"] += 1
patterns.append({
    "id": "verb_prep", "name": "动词+介词搭配",
    "form": "V + wiv/froo/to/…",
    "count": sum(vp_c.values()),
    "examples": [f"{k} ×{c}" for k, c in vp_c.most_common(4)],
})
# P6 主谓宾三元组（V 为中心：左主语 右宾语，均为字母词）
svo_c = Counter()
svo_ex = {}
for t, p, s in texts:
    tk = toks(t)
    for i in range(1, len(tk) - 1):
        if tk[i] in VERBS and tk[i - 1].isalpha() and tk[i + 1].isalpha():
            key = f"{tk[i-1]} {tk[i]} {tk[i+1]}"
            svo_c[key] += 1
            svo_ex.setdefault(key, t)
top_svos = [
    {"triple": k, "count": c, "example": svo_ex[k]}
    for k, c in svo_c.most_common(12)
]
patterns.append({
    "id": "svo", "name": "主谓宾骨架",
    "form": "(det/ork-noun) V (ork-noun)",
    "count": sum(svo_c.values()),
    "examples": [f"{k}  e.g. {svo_ex[k][:60]}" for k, _ in svo_c.most_common(3)],
})

# ---------- 中文虚词剥离表 + 指示词映射（引擎规则） ----------
# 虚词剥离表：particle + 助动词/能愿动词/结构助词（Ork 语法无对应形态，翻译时剥离）
# 注意：否定词(不/没)、代词、实词不在此表——剥掉会改变句意，宁可保留原文标记未收录
DROP_CHARS = list("的了们是在和与就都也都很把被吗呢啊吧之于并而却只又再还太极最更着过会能该须需地得跟同向从到用为给者")
CH_ADD = {
    "这": "Dis", "那": "Dat", "这个": "Dis", "那个": "Dat",
    "男孩": "Boyz", "男孩们": "Boyz", "什么": "Wot",
}

# ---------- 试试示例池 ----------
# zh2ork：人工对齐——中文侧自拟，兽人语侧为语料库原句（verbatim）
ZH_EXAMPLES = [
    {"zh": "就是这个门！", "ork": "So dis gate!", "page": 34},
    {"zh": "它在人类城市下面？哪儿？", "ork": "It's under da humie city? Where?", "page": 34},
    {"zh": "战争头目死了。战争头目万岁。", "ork": "Da warboss is dead. Long live da warboss.", "page": 33},
    {"zh": "你杀了个兽人！是个放牧员！", "ork": "Ya killed an ork! A runtherd!", "page": 40},
    {"zh": "那儿有一堆大军阀都想当战争头目", "ork": "Dere's a bunch of big bosses wot all wanna be warboss", "page": 38},
    {"zh": "我只会抓到你。", "ork": "I'll only catch ya.", "page": 39},
    {"zh": "革命万岁", "ork": "Long live da Revolushun", "page": 39},
    {"zh": "你说什么，谁会在乎？！", "ork": "Wotcha mean, who's gonna care?!", "page": 38},
    {"zh": "小声点！", "ork": "Keep yer voice down!", "page": 38},
    {"zh": "现在试着躲躲看！", "ork": "Try dodgin' me now!", "page": 39},
    # ---- 第二批：会话蒸馏对齐（兽人语侧为语料库原句 verbatim）----
    {"zh": "战争头目不光要能打，还得是最会捣鼓的！", "ork": "A warboss ain't just da best fighter, he's gotta be da best finker!", "page": 33},
    {"zh": "他得带小子们去最好的残羹和最好的战利品！", "ork": "He's gotta lead da boyz to da best scraps, and da best loot!", "page": 33},
    {"zh": "还得快点干，免得我们无聊！", "ork": "An' he's gotta do it quick, so we don't get bored!", "page": 33},
    {"zh": "伟大绿色对我说话了，给我看了点特别的东西。", "ork": "Da Great Green spoke to me, an' it showed me somefing speshul.", "page": 33},
    {"zh": "我预见到这个了，我看见了好多东西。", "ork": "I saw dis comin', I saw a lotta fings.", "page": 33},
    {"zh": "我们需要一个有远见的兽人。", "ork": "We need an ork wiv vision.", "page": 33},
    {"zh": "他就是那个要带瓦加去星辰的人！", "ork": "He's da one wot's gonna take the Waaagh! to da stars!", "page": 34},
    {"zh": "他就是那个要烧掉整个星系的人！", "ork": "He's da one wot's gonna burn da galaxy down!", "page": 34},
    {"zh": "他们会因为这个杀了我们！", "ork": "Dey're gonna kill us for dis!", "page": 38},
    {"zh": "那不是这个瓦加需要的。", "ork": "Dat's not wot dis Waaagh! needs.", "page": 33},
    {"zh": "所以那个要领导瓦加的兽人，就是第一个到那道门的头目！", "ork": "So da ork wot's gonna lead da Waaagh! is da boss wot gets to dat gate first!", "page": 34},
    {"zh": "所以我们怎么知道新战争头目是谁，就像这样，", "ork": "So da way we're gonna find out who da new warboss is gonna be, is like dis,", "page": 33},
    {"zh": "而且不会是靠毁掉另一个兽人！", "ork": "An' it's not gonna be by just duffin' up anuvver ork!", "page": 33},
    {"zh": "我没看见下一个战争头目是谁……", "ork": "I didn't see who da next warboss would be…", "page": 33},
    {"zh": "……但我看见了他会怎么现身，", "ork": "…but I did see how he will reveal himself,", "page": 33},
    {"zh": "是尖耳朵 skrawnie 小子们造的。", "ork": "Built by da pointy-eared skrawnie gits.", "page": 34},
    {"zh": "如果找到它，那道门就意味着我们不用靠船移动了！", "ork": "If we find it, dat gate means we ain't gonna need to rely on da ships to move about!", "page": 34},
    {"zh": "我们可以直接穿过去，走一段，然后出来到有更多小子可以踩的地方。", "ork": "We can just go froo it, walk for a bit, an' den come out somewhere dere's a bunch more gits to stomp.", "page": 34},
    {"zh": "之后，我们可以把同一件事再做一遍，再一遍，再一遍！", "ork": "An' after dat, we can do da same fing again, an' again, an' again!", "page": 34},
    {"zh": "你不得不去找！", "ork": "Yoo're gonna hafta go lookin'!", "page": 34},
]
# ork2zh：自动抽样语料原句
random.seed(20261207)
pool = [(t, p) for t, p, s in texts if 40 < len(t) < 160]
ORk2ZH_EXAMPLES = [{"text": t, "page": p} for t, p in random.sample(pool, min(8, len(pool)))]

out = {
    "version": 1,
    "corpus_lines_analyzed": len(texts),
    "patterns": patterns,
    "top_nps": top_nps,
    "top_svos": top_svos,
    "drop_chars": DROP_CHARS,
    "ch_add": CH_ADD,
    "examples": {"zh2ork": ZH_EXAMPLES, "ork2zh": ORk2ZH_EXAMPLES},
}
OUT.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
print(f"OK -> {OUT}")
print(f"analyzed={len(texts)} patterns={len(patterns)} nps={len(top_nps)} svos={len(top_svos)}")
for p in patterns:
    print(f"  {p['id']:12s} count={p['count']:5d}  {p['name']}")