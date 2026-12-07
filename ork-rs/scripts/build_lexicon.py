# -*- coding: utf-8 -*-
"""逆向语料 -> 构建增强版兽人语词典 lexicon_v2.json
输入:
  D:\Downloads\ork_archive\_scratch\corpus_raw.json   (4451 条对白, high/med 词命中)
  ork-translator\data\lexicon.json                     (旧词典: alphabet52/words118/ch2ork134)
输出:
  ork-rs\data\lexicon_v2.json                          (嵌入 Rust 二进制的增强词典)
"""
import json, re, random
from collections import Counter
from pathlib import Path

RAW = Path(r"D:\Downloads\ork_archive\_scratch\corpus_raw.json")
OLD = Path(r"C:\Users\Aa140\Documents\deepseek-harness\default-workspace\ork-translator\data\lexicon.json")
OUT = Path(__file__).resolve().parent.parent / "data" / "lexicon_v2.json"

raw = json.loads(RAW.read_text(encoding="utf-8"))
old = json.loads(OLD.read_text(encoding="utf-8"))

# ---------- 1. 词频聚合 ----------
freq = Counter()
for e in raw:
    for w in (e.get("high") or []) + (e.get("med") or []):
        freq[w.lower()] += 1

# ---------- 2. 新增词条(语料逆向 + 人工中文释义) ----------
# ork -> (zh, en, 类别)
NEW_WORDS = {
    "grots":      ("格罗特们", "grots (pl.)", "生物"),
    "humie":      ("人类", "humie / human", "种族"),
    "humies":     ("人类们", "humies (pl.)", "种族"),
    "mork":       ("莫克(暴力之神)", "Mork, god of brutality", "神明"),
    "gork":       ("哥克(狡诈之神)", "Gork, god of cunning", "神明"),
    "gork and mork": ("哥克和莫克(双子神)", "Gork and Mork, Ork twin gods", "神明"),
    "gorkamorka": ("哥克莫尔卡(双神/兽人球赛)", "Gorkamorka", "神明"),
    "waaagh":     ("瓦加(战吼/战争能量)", "Waaagh! war-cry & energy", "概念"),
    "warboss":    ("大军阀", "Warboss", "职位"),
    "big boss":   ("大军阀头目", "Big Boss", "职位"),
    "squigs":     ("沙格们", "squigs (pl.)", "生物"),
    "choppa":     ("大砍刀", "Choppa, close-combat axe", "武器"),
    "choppas":    ("大砍刀们", "Choppas (pl.)", "武器"),
    "gitz":       ("崽子们", "gitz (pl.)", "称呼"),
    "dakka":      ("哒咔火力", "Dakka, volume of fire", "武器"),
    "trukk":      ("兽人卡车", "Trukk", "载具"),
    "runtherd":   ("放牧员", "Runtherd, herds grots/squigs", "职位"),
    "squiggoth":  ("巨型沙格", "Squiggoth, giant beast", "生物"),
    "painboy":    ("兽医", "Painboy, Ork medic", "职位"),
    "slugga":     ("沙枪", "Slugga, Ork pistol", "武器"),
    "weirdboy":   ("灵能小子", "Weirdboy, psychic Ork", "职位"),
    "stikkbomb":  ("投弹", "Stikkbomb", "武器"),
    "stikkbombs": ("投弹们", "Stikkbombs (pl.)", "武器"),
    "big mek":    ("大机械师", "Big Mek", "职位"),
    "warbiker":   ("战轮骑手", "Warbiker", "职位"),
    "deff":       ("糟透", "deff, bad/awful", "形容词"),
    "deffkilla":  ("疯砍王", "Deffkilla Wartrike", "职位"),
    "mekaniak":   ("机械狂", "Mekaniak", "称呼"),
    "meganob":    ("巨牛", "Meganob, big Ork warrior", "称呼"),
    "skarsnik":   ("斯卡斯尼克", "Skarsnik, Bad Moons Warboss", "人名"),
    "ghazghkull": ("加兹库勒", "Ghazghkull, Prophet of Waaagh", "人名"),
    "grotsnik":   ("格罗茨尼克", "Grotsnik da Mad Dok", "人名"),
    "thraka":     ("斯拉卡", "Thraka", "人名"),
    "gazrot":     ("加兹罗特", "Gazrot", "人名"),
}
# 新增 中->兽人语 映射(旧表没有的)
NEW_CH2ORK = {
    "人类": "Humie", "兽人": "Ork", "神": "Gork", "卡车": "Trukk",
    "军医": "Painboy", "灵能者": "Weirdboy", "砍刀": "Choppa", "手枪": "Slugga",
    "投弹": "Stikkbomb", "放牧员": "Runtherd", "火力": "Dakka", "摩托": "Warbiker",
    "大军阀": "Warboss", "大老板": "Big Boss", "机械师": "Mek", "战吼": "Waaagh",
    "巨兽": "Squiggoth", "沙格兽": "Squiggoth", "糟糕": "Deff",
}

# ---------- 3. 例句抽取(每词最多2条, 短句优先) ----------
def clean(t):
    t = re.sub(r'^[\s"\u2018\u2019\u201c\u201d\'\-]+', '', t.strip())
    t = re.sub(r'[\s"\u2018\u2019\u201c\u201d\'\-]+$', '', t)
    t = re.sub(r'\s+', ' ', t)
    return t.strip()

examples = {w: [] for w in list(NEW_WORDS) + [w["ork"].lower() for w in old["words"]]}
by_word = {}
for e in raw:
    t = clean(e["text"])
    if not (30 < len(t) < 260):
        continue
    tl = t.lower()
    for w in examples:
        if len(w) < 4:
            continue
        if re.search(r'(?<![a-z])' + re.escape(w) + r'(?![a-z])', tl):
            by_word.setdefault(w, []).append((e.get("tier", 9), t))

for w, lst in by_word.items():
    lst.sort(key=lambda x: (x[0], len(x[1])))
    seen = set()
    for _, t in lst:
        key = t[:60]
        if key in seen:
            continue
        seen.add(key)
        examples[w].append(t)
        if len(examples[w]) >= 2:
            break

# ---------- 3.4 中文战锤圈黑话/通用译名（整词映射，禁止逐字拆译） ----------
# 来源: 萌娘百科"欧克蛮人"、vgover 阵营聚焦、B站LEX翻译、
#       游侠网 Brazen 绿皮翻译、贴吧/NGA 社区用语、全战汉化
CN_SLANG = {
    "老大": "Boss",          # 社区最常用: 兽人老大
    "打仗老大": "Warboss",
    "大头目": "Warboss",
    "战争头目": "Warboss",   # LEX/全战通用译名
    "战争首领": "Warboss",   # 战争黎明译名
    "大只佬": "Big Boss",    # 全战汉化顶尖翻译
    "绿皮": "Ork",           # 社区俗称
    "欧克": "Ork",
    "欧克兽人": "Ork",
    "搞哥": "Gork",          # 社区对 Gork 的爱称
    "毛哥": "Mork",          # 社区对 Mork 的爱称
    "搞哥和毛哥": "Gork and Mork",
    "搞哥毛哥": "Gork and Mork",
    "小子": "Boyz",          # boyz 通用译名
    "屁精": "Grot",          # gretchin 社区译名
    "格罗特": "Grot",
    "史古格": "Squig",       # 官方/社区音译
    "大砍刀": "Choppa",
    "战斗卡车": "Trukk",
    "技术小子": "Mek",       # Mekboyz 通用译名
    "绿潮": "Waaagh",        # waaagh 名词义(大战役)
    "头头": "Nob",
}

# ---------- 3.45 中文→英文兜底表（第二层 fallback；第一层 ch2ork 未命中时启用） ----------
# 兽人语本质是"带口音的英语"，兜底词插英文比插中文字符自然；
# 仅收高频通用词，不与 ch2ork 冲突（第一层优先）；兜底表也没有的才保留原文。
FALLBACK_EN = {
    "时候": "time", "时间": "time", "赢": "win", "带领": "lead", "领导": "lead",
    "需要": "need", "更多": "more", "我们": "we", "你们": "you", "他们": "they",
    "咱们": "we", "打": "fight", "吃": "eat", "喝": "drink", "看": "see",
    "走": "walk", "来": "come", "去": "go", "说": "say", "想": "think",
    "知道": "know", "认为": "reckon", "想要": "want", "必须": "must",
    "可以": "can", "能够": "can", "是": "be", "有": "have", "没有": "haven't",
    "不": "not", "很": "very", "太": "too", "最": "most", "都": "all",
    "也": "also", "就": "just", "还": "still", "再": "again", "这": "this",
    "那": "that", "哪": "which", "谁": "who", "什么": "what", "怎么": "how",
    "多少": "how-many", "哪里": "where", "现在": "now", "今天": "today",
    "明天": "tomorrow", "昨天": "yesterday", "地方": "place", "东西": "thing",
    "事情": "matter", "工作": "work", "战争": "war", "战斗": "battle",
    "军队": "army", "城市": "city", "船": "ship", "武器": "weapon",
    "枪": "gun", "刀": "knife", "朋友": "friend", "敌人": "enemy",
    "部落": "tribe", "氏族": "clan", "神": "god", "力量": "power",
    "荣誉": "glory", "荣耀": "glory", "死亡": "death", "死": "die",
    "杀": "kill", "血": "blood", "火": "fire", "绿": "green", "大": "big",
    "小": "small", "多": "many", "少": "few", "好": "good", "坏": "bad",
    "快": "fast", "慢": "slow", "强": "strong", "弱": "weak",
    "勇敢": "brave", "害怕": "afraid", "高兴": "happy", "生气": "angry",
    "防守": "defend", "守": "guard", "跑": "run", "跳": "jump",
    "飞": "fly", "建": "build", "造": "make", "修": "fix",
    "破坏": "destroy", "保护": "protect", "帮助": "help", "跟随": "follow",
    "命令": "order", "服从": "obey", "背叛": "betray", "活": "live",
    "出生": "born", "成长": "grow", "学习": "learn", "教": "teach",
    "休息": "rest", "睡觉": "sleep", "起床": "wake", "你": "you",
    "他": "he", "她": "she", "它": "it", "所有": "all", "每个": "every",
    "一些": "some", "很多": "many", "一点": "a-bit", "非常": "very",
    "特别": "special", "真的": "really", "也许": "maybe", "可能": "maybe",
    "一定": "certainly", "终于": "finally", "突然": "suddenly",
    "一直": "always", "经常": "often", "有时候": "sometimes",
    "因为": "because", "所以": "so", "但是": "but", "如果": "if",
    "然后": "then", "首先": "first", "最后": "finally", "或者": "or",
    "跟": "with", "同": "with", "向": "toward", "从": "from",
    "到": "to", "用": "with", "为": "for", "给": "for",
    "万岁": "long live", "死了": "died", "死亡": "death", "活着": "alive",
}

# ---------- 3.46 英文→中文 兜底（ork2zh 方向：语料里混排的通用英语动词/系词） ----------
EN_FN_ZH = {
    "die": "死", "dead": "死的", "died": "死了", "live": "活", "alive": "活",
    "is": "是", "are": "是", "was": "是", "were": "是", "be": "是",
    "not": "不", "no": "不", "yes": "是", "all": "所有", "very": "很",
    "too": "太", "big": "大", "small": "小", "good": "好", "bad": "坏",
    "go": "走", "come": "来", "see": "看", "know": "知道", "want": "想要",
    "must": "必须", "kill": "杀", "fight": "打", "war": "战争",
    "city": "城市", "gate": "门", "ship": "船", "gun": "枪", "blood": "血",
    "fire": "火", "green": "绿", "strong": "强", "fast": "快",
    "now": "现在", "today": "今天", "long": "长", "dead": "死的",
    "long live": "万岁",
}

# ---------- 3.5 兽人语功能词（语料高频，逆向用） ----------
ORK_FN_WORDS = {
    "da": "那（冠词）", "dat": "那", "dat's": "那是", "dis": "这",
    "wot": "什么", "wotcha": "什么", "wher": "哪里",
    "ya": "你", "yaa": "你", "yoo": "你", "yer": "你的", "yoor": "你的",
    "dey": "他们", "dem": "他们", "dose": "那些", "dem's": "他们的",
    "dere": "那里", "dere's": "there is",
    "wiv": "用·和", "wid": "用·和",
    "an": "和", " coz": "因为", "coz": "因为", "cause": "因为",
    "iz": "是", "woz": "是（过去）", "wuz": "是（过去）", "ain't": "不是",
    "dunno": "不知道", "reckon": "认为",
    "lotta": "很多", "lotsa": "很多", "nuff": "足够",
    "gotta": "必须", "hafta": "必须", "gonna": "将要",
    "comin": "来了", "comin'": "来了",
    "uf": " if", "if": "如果", "den": "然后", "zen": "然后",
    "moz": "更多", "moar": "更多",
}

# ---------- 4. 合并输出 ----------
words_out = []
old_keys = {w["ork"].lower() for w in old["words"]}
for w in old["words"]:
    d = dict(w)
    d["freq"] = freq.get(w["ork"].lower(), 0)
    d["examples"] = examples.get(w["ork"].lower(), [])
    words_out.append(d)
for w, (zh, en, cat) in NEW_WORDS.items():
    if w in old_keys:
        continue
    words_out.append({
        "ork": w.title() if " " not in w else " ".join(p.title() for p in w.split()),
        "en": en, "zh": zh, "cat": cat,
        "freq": freq.get(w, 0), "examples": examples.get(w, []),
    })

ch2ork = dict(old["ch2ork"])
for k, v in NEW_CH2ORK.items():
    ch2ork.setdefault(k, v)
# 黑话整词映射优先级最高（覆盖旧表可能的逐字拆译入口）
ch2ork.update(CN_SLANG)

# ork->zh 反向表(供 兽->中 模式)
ork2zh = {}
for w in words_out:
    ork2zh[w["ork"].lower()] = w["zh"]
for k, v in ch2ork.items():
    ork2zh.setdefault(v.lower(), k)
for k, v in ORK_FN_WORDS.items():
    ork2zh.setdefault(k.strip(), v)
for k, v in EN_FN_ZH.items():
    ork2zh.setdefault(k, v)

out = {
    "source": "兽人语对照表_v2.xlsx + GW40K小说语料逆向(4451句/73书)",
    "version": 2,
    "stats": {
        "corpus_lines": len(raw),
        "books_with_hits": 73,
        "distinct_ork_tokens": len(freq),
        "words": len(words_out),
        "ch2ork": len(ch2ork),
    },
    "alphabet": old["alphabet"],
    "words": words_out,
    "ch2ork": ch2ork,
    "ork2zh": ork2zh,
}
# ---------- 5. 合并语法挖掘产物（grammar_mine.py 先行生成） ----------
GPATH = OUT.parent / "grammar_v1.json"
if GPATH.exists():
    g = json.loads(GPATH.read_text(encoding="utf-8"))
    ch2ork.update(g.get("ch_add", {}))
    out["drop_chars"] = g.get("drop_chars", [])
    out["grammar"] = g.get("patterns", [])
    out["top_nps"] = g.get("top_nps", [])
    out["top_svos"] = g.get("top_svos", [])
    out["examples"] = g.get("examples", {})

# 英文兜底层无条件写入：CC-CEDICT 派生表（40997 条，含单字）打底 + 精选表覆盖
CEDICT_FB = OUT.parent / "cedict_fb.json"
fallback = {}
if CEDICT_FB.exists():
    fallback.update(json.loads(CEDICT_FB.read_text(encoding="utf-8")))
fallback.update(FALLBACK_EN)  # 精选表优先（手工挑的更贴语境）
out["fallback_en"] = fallback

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
print(f"OK -> {OUT}")
print(f"words={len(words_out)} ch2ork={len(ch2ork)} ork2zh={len(ork2zh)} alphabet={len(old['alphabet'])}")
print("new words with examples:", sum(1 for w in words_out if w.get('examples')))