# -*- coding: utf-8 -*-
"""PoC：Haidass-Translate-143M 词级兜底质量实测。
前置：GGUF 已下载 + `ollama create haidass-test -f Modelfile`。
对比两种提示：裸词 vs "Translate to English: X"，贪心 temp=0。
"""
import json, time, urllib.request

WORDS = ["开始", "会议", "经济", "聪明", "思考", "研究", "计划", "希望", "美丽",
         "危险", "安全", "和平", "胜利", "失败", "快速", "谨慎", "犹豫", "慷慨",
         "残忍", "智慧"]
URL = "http://127.0.0.1:11434/api/generate"


def gen(word, mode):
    content = word if mode == "word" else f"Translate to English: {word}"
    body = json.dumps({
        "model": "haidass-test",
        "messages": [{"role": "user", "content": content}],
        "stream": False,
        "options": {"temperature": 0, "num_predict": 48},
    }).encode()
    req = urllib.request.Request(URL, data=body, headers={"Content-Type": "application/json"})
    t0 = time.time()
    with urllib.request.urlopen(req, timeout=180) as r:
        d = json.loads(r.read().decode())
    return d["response"].strip(), (time.time() - t0) * 1000


print(f"{'词':<6} {'裸词提示':<28} {'ms':>6}  {'指令提示':<28} {'ms':>6}")
lat = []
for w in WORDS:
    a, ma = gen(w, "word")
    b, mb = gen(w, "instr")
    lat += [ma, mb]
    print(f"{w:<6} {a[:26]:<28} {ma:6.0f}  {b[:26]:<28} {mb:6.0f}")
print(f"\n平均延迟: {sum(lat)/len(lat):.0f} ms")