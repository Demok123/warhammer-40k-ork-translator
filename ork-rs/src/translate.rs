//! 翻译引擎：中→兽人语（语义 longest-match）与 兽人语→中（逆向）。
//! 策略移植自旧版 ork_core.py，去掉音译（用户已否决拼音输出）。
use serde::Serialize;
use std::collections::HashMap;

use crate::lexicon::{AlphabetEntry, Examples, Lexicon, Pattern, WordEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Semantic,    // 词典意译
    OrkWord,     // 本身就是兽人语词
    EnFallback,  // 英文兜底（中文→通用英文）
    Symbol,      // 标点/符号
    Number,      // 数字
    Missing,     // 未收录（保留原文）
}

#[derive(Debug, Clone, Serialize)]
pub struct Piece {
    pub src: String,
    pub out: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, Serialize)]
pub struct TransResult {
    pub mode: String,
    pub input: String,
    pub text: String,
    /// 英文中间层（仅 zh2ork 模式；语料/词典实证的英文 gloss）
    pub text_en: String,
    pub pieces: Vec<Piece>,
    pub matched: usize,
    pub missing: usize,
    pub coverage: f64,
}

pub fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x9FFF)
}

fn norm_en(s: &str) -> String {
    s.trim().to_lowercase().replace('\u{2019}', "'")
}

fn fold_doubles(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if prev != Some(c) {
            out.push(c);
        }
        prev = Some(c);
    }
    out
}

/// 中文同义词拆分（对应旧版 _split_zh：括号内容 + 、，,;；/或 分隔）
fn split_zh_terms(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut inner: Vec<String> = vec![];
    let mut outer = String::new();
    let mut cur_inner: Option<String> = None;
    for c in s.chars() {
        match c {
            '\u{ff08}' | '(' => cur_inner = Some(String::new()),
            '\u{ff09}' | ')' => {
                if let Some(x) = cur_inner.take() {
                    inner.push(x);
                }
            }
            _ => {
                if let Some(ref mut x) = cur_inner {
                    x.push(c);
                } else {
                    outer.push(c);
                }
            }
        }
    }
    let add = |p: &str, out: &mut Vec<String>| {
        let p = p.trim();
        if !p.is_empty() && !out.iter().any(|x| x == p) {
            out.push(p.to_string());
        }
    };
    for part in outer.split(['\u{3001}', '\u{ff0c}', ',', ';', '\u{ff1b}', '/', '\u{6216}']) {
        add(part, &mut out);
    }
    for part in &inner {
        for p in part.split(['\u{3001}', '\u{ff0c}', ',', ';', '\u{ff1b}', '/', '\u{6216}']) {
            add(p, &mut out);
        }
    }
    out
}

/// 英文同义词拆分（对应旧版 _split_en：;,/ 或 " or " 分隔）
fn split_en_terms(s: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for p in s.split([';', ',', '/', '\u{ff1b}', '\u{ff0c}']) {
        let p = p.trim().to_lowercase().replace('\u{2019}', "'");
        for q in p.split(" or ") {
            let q: String = q.split_whitespace().collect::<Vec<_>>().join(" ");
            if !q.is_empty() && !out.iter().any(|x| *x == q) {
                out.push(q);
            }
        }
    }
    out
}

pub struct Engine {
    pub words: Vec<WordEntry>,
    pub alphabet: Vec<AlphabetEntry>,
    pub zh_map: HashMap<String, String>,
    pub zh_max: usize,
    pub en_map: HashMap<String, String>,
    pub en_phrases: HashMap<String, String>,
    pub en_phrase_max: usize,
    pub ork_map: HashMap<String, String>,
    pub ork2zh: HashMap<String, String>,
    pub ork_phrases: HashMap<String, String>,
    pub ork_phrase_max: usize,
    /// 中文虚词剥离表（语法挖掘：Ork 无对应虚词，翻译时剥离）
    pub drop_chars: std::collections::HashSet<char>,
    /// 中文→英文兜底表（第一层未命中时启用）
    pub fallback_en: HashMap<String, String>,
    pub fb_max: usize,
    /// 中文词目 → 英文 gloss（words.zh 同义词的平行 en）
    pub zh2en: HashMap<String, String>,
    /// 兽人语词 → 英文 gloss（语料/词典实证）
    pub en_lookup: HashMap<String, String>,
    pub examples: Examples,
    pub grammar: Vec<Pattern>,
    pub top_nps: Vec<serde_json::Value>,
    pub top_svos: Vec<serde_json::Value>,
}

impl Engine {
    pub fn build(lex: &Lexicon) -> Engine {
        let mut en_map: HashMap<String, String> = HashMap::new();
        let mut en_phrases: HashMap<String, String> = HashMap::new();
        let mut ork_map: HashMap<String, String> = HashMap::new();
        let mut zh_map: HashMap<String, String> = HashMap::new();

        for e in &lex.words {
            ork_map.entry(norm_en(&e.ork)).or_insert_with(|| e.ork.clone());
            for syn in split_en_terms(&e.en) {
                if syn.contains(' ') {
                    en_phrases.entry(syn).or_insert_with(|| e.ork.clone());
                } else {
                    en_map.entry(syn).or_insert_with(|| e.ork.clone());
                }
            }
            for term in split_zh_terms(&e.zh) {
                if term.chars().any(is_cjk) {
                    zh_map.entry(term).or_insert_with(|| e.ork.clone());
                }
            }
        }
        // ch2ork 直接映射优先级最高（与旧版一致）
        for (k, v) in &lex.ch2ork {
            if k.chars().any(is_cjk) {
                zh_map.insert(k.clone(), v.clone());
            }
        }
        let zh_max = zh_map.keys().map(|t| t.chars().count()).max().unwrap_or(1);
        let en_phrase_max = en_phrases.keys().map(|k| k.split(' ').count()).max().unwrap_or(1);

        let mut ork2zh_single: HashMap<String, String> = HashMap::new();
        let mut ork_phrases: HashMap<String, String> = HashMap::new();
        for (k, v) in &lex.ork2zh {
            let k = k.to_lowercase();
            if k.contains(' ') {
                ork_phrases.insert(k.clone(), v.clone());
            } else {
                ork2zh_single.insert(k.clone(), v.clone());
            }
        }
        let ork_phrase_max = ork_phrases.keys().map(|k| k.split(' ').count()).max().unwrap_or(1);

        let mut zh2en: HashMap<String, String> = HashMap::new();
        let mut en_lookup: HashMap<String, String> = HashMap::new();
        for e in &lex.words {
            let syns = split_en_terms(&e.en);
            if let Some(first) = syns.first() {
                en_lookup.entry(norm_en(&e.ork)).or_insert_with(|| first.clone());
            }
            for term in split_zh_terms(&e.zh) {
                if term.chars().any(is_cjk) {
                    if let Some(first) = syns.first() {
                        zh2en.entry(term).or_insert_with(|| first.clone());
                    }
                }
            }
        }
        let drop_chars: std::collections::HashSet<char> = lex
            .drop_chars
            .iter()
            .filter_map(|s| s.chars().next())
            .collect();

        Engine {
            words: lex.words.clone(),
            alphabet: lex.alphabet.clone(),
            zh_map,
            zh_max,
            en_map,
            en_phrases,
            en_phrase_max,
            ork_map,
            ork2zh: ork2zh_single,
            ork_phrases,
            ork_phrase_max,
            drop_chars,
            fb_max: lex.fallback_en.keys().map(|k| k.chars().count()).max().unwrap_or(1),
            fallback_en: lex.fallback_en.clone(),
            zh2en,
            en_lookup,
            examples: lex.examples.clone(),
            grammar: lex.grammar.clone(),
            top_nps: lex.top_nps.clone(),
            top_svos: lex.top_svos.clone(),
        }
    }

    // ---------- 分词 ----------
    /// 对应旧版 TOKEN_RE: [A-Za-z][A-Za-z'’-]* | \d+ | [^\sA-Za-z0-9]+
    fn tokenize(s: &str) -> Vec<(usize, usize, String)> {
        let mut out = vec![];
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < s.len() {
            let c = s[i..].chars().next().unwrap();
            if c.is_ascii_alphabetic() {
                let start = i;
                while i < s.len() {
                    let c = s[i..].chars().next().unwrap();
                    if c.is_ascii_alphabetic() || c == '\'' || c == '\u{2019}' || c == '-' {
                        i += c.len_utf8();
                    } else {
                        break;
                    }
                }
                out.push((start, i, s[start..i].to_string()));
            } else if c.is_ascii_digit() {
                let start = i;
                while i < s.len() {
                    let c = s[i..].chars().next().unwrap();
                    if c.is_ascii_digit() {
                        i += c.len_utf8();
                    } else {
                        break;
                    }
                }
                out.push((start, i, s[start..i].to_string()));
            } else if c.is_whitespace() {
                // 空白是分隔符，不产生 token（对应 TOKEN_RE 语义），直接跳过
                i += c.len_utf8();
            } else {
                let start = i;
                while i < s.len() {
                    let c = s[i..].chars().next().unwrap();
                    if c.is_whitespace() || c.is_ascii_alphabetic() || c.is_ascii_digit() {
                        break;
                    }
                    i += c.len_utf8();
                }
                out.push((start, i, s[start..i].to_string()));
            }
        }
        let _ = bytes;
        out
    }

    // ---------- 中文 → 兽人语 ----------
    fn zh_hit(&self, chars: &[char], i: usize) -> Option<(usize, String)> {
        let max = self.zh_max.min(chars.len() - i);
        for l in (1..=max).rev() {
            let term: String = chars[i..i + l].iter().collect();
            if let Some(ork) = self.zh_map.get(&term) {
                return Some((l, ork.clone()));
            }
        }
        None
    }

    /// 英文兜底命中（min_len 起向上贪心；min_len=2 用于"词优先于虚词剥离"）
    fn fb_hit_from(&self, chars: &[char], i: usize, min_len: usize) -> Option<(usize, String)> {
        let max = self.fb_max.min(chars.len() - i);
        for l in (min_len..=max).rev() {
            let term: String = chars[i..i + l].iter().collect();
            if let Some(en) = self.fallback_en.get(&term) {
                return Some((l, en.clone()));
            }
        }
        None
    }

    fn fb_hit(&self, chars: &[char], i: usize) -> Option<(usize, String)> {
        self.fb_hit_from(chars, i, 1)
    }

    fn zh_translate(&self, seg: &str) -> Vec<Piece> {
        let chars: Vec<char> = seg.chars().collect();
        let n = chars.len();
        let mut pieces = vec![];
        let mut i = 0;
        while i < n {
            if !is_cjk(chars[i]) {
                let mut j = i;
                while j < n && !is_cjk(chars[j]) {
                    j += 1;
                }
                let run: String = chars[i..j].iter().collect();
                pieces.push(Piece { src: run.clone(), out: run, kind: Kind::Symbol });
                i = j;
                continue;
            }
            if let Some((len, ork)) = self.zh_hit(&chars, i) {
                let term: String = chars[i..i + len].iter().collect();
                pieces.push(Piece { src: term, out: ork, kind: Kind::Semantic });
                i += len;
                continue;
            }
            // 第二层 a：多字英文兜底词（词优先于单字虚词剥离，防"会议"被"会"拆坏）
            if let Some((len, en)) = self.fb_hit_from(&chars, i, 2) {
                let term: String = chars[i..i + len].iter().collect();
                pieces.push(Piece { src: term, out: en, kind: Kind::EnFallback });
                i += len;
                continue;
            }
            // 语法层：单字中文虚词剥离（Ork 语法无对应虚词）
            if self.drop_chars.contains(&chars[i]) {
                let s: String = chars[i..i + 1].iter().collect();
                pieces.push(Piece { src: s, out: String::new(), kind: Kind::Symbol });
                i += 1;
                continue;
            }
            // 第二层 b：单字英文兜底（CEDICT 单字条目，任何汉字都有英文出口）
            if let Some((len, en)) = self.fb_hit(&chars, i) {
                let term: String = chars[i..i + len].iter().collect();
                pieces.push(Piece { src: term, out: en, kind: Kind::EnFallback });
                i += len;
                continue;
            }
            // 第三层：未命中的连续汉字 → 保留原文并标记
            let mut j = i + 1;
            while j < n
                && is_cjk(chars[j])
                && !self.drop_chars.contains(&chars[j])
                && self.zh_hit(&chars, j).is_none()
                && self.fb_hit(&chars, j).is_none()
            {
                j += 1;
            }
            let run: String = chars[i..j].iter().collect();
            pieces.push(Piece { src: run.clone(), out: run, kind: Kind::Missing });
            i = j;
        }
        pieces
    }

    // ---------- 英文/兽人语 token ----------
    fn phrase_at(
        &self,
        seg: &str,
        toks: &[(usize, usize, String)],
        i: usize,
        ork_mode: bool,
    ) -> Option<(usize, String)> {
        let maxw = if ork_mode { self.ork_phrase_max } else { self.en_phrase_max };
        let mut words = vec![toks[i].2.to_lowercase()];
        let mut j = i;
        while j + 1 < toks.len() && words.len() < maxw {
            let (ns, _, nw) = &toks[j + 1];
            if !nw.chars().next().map_or(false, |c| c.is_alphabetic()) {
                break;
            }
            let gap = &seg[toks[j].1..*ns];
            if !gap.chars().all(|c| c.is_whitespace()) {
                break;
            }
            j += 1;
            words.push(nw.to_lowercase());
        }
        let map = if ork_mode { &self.ork_phrases } else { &self.en_phrases };
        for l in (2..=words.len()).rev() {
            let key = words[..l].join(" ");
            if let Some(v) = map.get(&key) {
                return Some((l, v.clone()));
            }
        }
        None
    }

    /// 对应旧版 _stems：'s / ies→y / es / s / ing,ed,er,est,ly + 双写还原 + i→y
    fn stems(low: &str) -> Vec<(String, bool)> {
        let mut v: Vec<(String, bool)> = vec![];
        let n = low.len();
        if low.ends_with("'s") && n > 3 {
            v.push((low[..n - 2].to_string(), false));
        }
        if low.ends_with("ies") && n > 4 {
            v.push((format!("{}y", &low[..n - 3]), true));
        }
        if low.ends_with("es") && n > 3 {
            v.push((low[..n - 2].to_string(), true));
            v.push((low[..n - 1].to_string(), true));
        }
        if low.ends_with('s') && n > 2 && !low.ends_with("ss") && !low.ends_with("us") && !low.ends_with("is") {
            v.push((low[..n - 1].to_string(), true));
        }
        for suf in ["ing", "ed", "er", "est", "ly"] {
            if low.ends_with(suf) && n - suf.len() >= 2 {
                let b = &low[..n - suf.len()];
                v.push((b.to_string(), false));
                v.push((format!("{}e", b), false));
                let bc: Vec<char> = b.chars().collect();
                if bc.len() > 2 && bc[bc.len() - 1] == bc[bc.len() - 2] {
                    v.push((bc[..bc.len() - 1].iter().collect(), false));
                }
                if bc.last() == Some(&'i') {
                    let stem: String = bc[..bc.len() - 1].iter().collect();
                    v.push((format!("{}y", stem), false));
                }
            }
        }
        v
    }

    /// 对应旧版 _lookup + _word：兽人语直用 > en_map > 双写折叠 > 词干还原
    fn word_lookup(&self, w: &str) -> Option<(String, Kind)> {
        let low = norm_en(w);
        if let Some(ork) = self.ork_map.get(&low) {
            return Some((ork.clone(), Kind::OrkWord));
        }
        if let Some(ork) = self.en_map.get(&low) {
            return Some((ork.clone(), Kind::Semantic));
        }
        let folded = fold_doubles(&low);
        if folded != low {
            if let Some(ork) = self.en_map.get(&folded).or_else(|| self.ork_map.get(&folded)) {
                return Some((ork.clone(), Kind::Semantic));
            }
        }
        for (stem, plural) in Self::stems(&low) {
            if let Some(ork) = self.en_map.get(&stem).or_else(|| self.ork_map.get(&stem)) {
                let mut o = ork.clone();
                if plural && !o.to_lowercase().ends_with('z') {
                    o.push('z');
                }
                return Some((o, Kind::Semantic));
            }
        }
        None
    }

    fn latin_translate(&self, seg: &str) -> Vec<Piece> {
        let toks = Self::tokenize(seg);
        let mut pieces = vec![];
        let mut i = 0;
        while i < toks.len() {
            let w = toks[i].2.clone();
            let first = w.chars().next();
            if !first.map_or(false, |c| c.is_alphabetic()) {
                let kind = if first.map_or(false, |c| c.is_numeric()) { Kind::Number } else { Kind::Symbol };
                pieces.push(Piece { src: w.clone(), out: w.clone(), kind });
                i += 1;
                continue;
            }
            if let Some((consumed, ork)) = self.phrase_at(seg, &toks, i, false) {
                let src: String = toks[i..i + consumed].iter().map(|t| t.2.clone()).collect::<Vec<_>>().join(" ");
                pieces.push(Piece { src, out: ork, kind: Kind::Semantic });
                i += consumed;
                continue;
            }
            match self.word_lookup(&w) {
                Some((out, kind)) => pieces.push(Piece { src: w, out, kind }),
                None => pieces.push(Piece { src: w.clone(), out: w, kind: Kind::Missing }),
            }
            i += 1;
        }
        pieces
    }

    // ---------- 兽人语 → 中文 ----------
    fn ork_word_to_zh(&self, w: &str) -> Option<String> {
        let low = norm_en(w);
        if let Some(zh) = self.ork2zh.get(&low) {
            return Some(zh.clone());
        }
        if let Some(ork) = self.ork_map.get(&low) {
            if let Some(entry) = self.words.iter().find(|e| norm_en(&e.ork) == low || e.ork == *ork) {
                if !entry.zh.is_empty() {
                    return Some(entry.zh.clone());
                }
            }
        }
        None
    }

    fn ork2zh_translate(&self, seg: &str) -> Vec<Piece> {
        let toks = Self::tokenize(seg);
        let mut pieces = vec![];
        let mut i = 0;
        while i < toks.len() {
            let w = toks[i].2.clone();
            let first = w.chars().next();
            if !first.map_or(false, |c| c.is_alphabetic()) {
                let kind = if first.map_or(false, |c| c.is_numeric()) { Kind::Number } else { Kind::Symbol };
                pieces.push(Piece { src: w.clone(), out: w.clone(), kind });
                i += 1;
                continue;
            }
            if let Some((consumed, zh)) = self.phrase_at(seg, &toks, i, true) {
                let src: String = toks[i..i + consumed].iter().map(|t| t.2.clone()).collect::<Vec<_>>().join(" ");
                pieces.push(Piece { src, out: zh, kind: Kind::Semantic });
                i += consumed;
                continue;
            }
            match self.ork_word_to_zh(&w) {
                Some(zh) => pieces.push(Piece { src: w.clone(), out: zh, kind: Kind::Semantic }),
                None => pieces.push(Piece { src: w.clone(), out: w.clone(), kind: Kind::Missing }),
            }
            i += 1;
        }
        pieces
    }

    // ---------- 组装 ----------
    fn join_pieces(pieces: &[Piece]) -> String {
        let mut buf = String::new();
        for p in pieces {
            if p.kind == Kind::Symbol {
                buf.push_str(&p.out);
                continue;
            }
            if !buf.is_empty() && !buf.ends_with([' ', '(', '[', '\u{ff08}', '\u{3010}', '\u{300a}']) {
                buf.push(' ');
            }
            buf.push_str(&p.out);
        }
        buf
    }

    fn cleanup_spaces(s: &str) -> String {
        const CLOSERS: &[char] = &[',', '.', ':', ';', '!', '?', '%', ')', ']', '}',
            '\u{ff0c}', '\u{3002}', '\u{ff1b}', '\u{ff1a}', '\u{ff01}', '\u{ff1f}', '\u{3001}', '\u{ff09}', '\u{3011}', '\u{300b}'];
        const OPENERS: &[char] = &['(', '[', '\u{ff08}', '\u{3010}', '\u{300a}'];
        let chars: Vec<char> = s.chars().collect();
        // 折叠空格
        let mut a: Vec<char> = vec![];
        for &c in &chars {
            if c == ' ' {
                if !a.is_empty() && a.last() != Some(&' ') {
                    a.push(' ');
                }
            } else {
                a.push(c);
            }
        }
        while a.first() == Some(&' ') { a.remove(0); }
        while a.last() == Some(&' ') { a.pop(); }
        // 删除前引标点前的空格
        let mut b: Vec<char> = vec![];
        for (i, &c) in a.iter().enumerate() {
            if c == ' ' {
                let mut j = i + 1;
                while j < a.len() && a[j] == ' ' { j += 1; }
                if j < a.len() && CLOSERS.contains(&a[j]) {
                    continue;
                }
            }
            b.push(c);
        }
        // 删除后引标点后的空格
        let mut d: Vec<char> = vec![];
        let mut last_was_opener = false;
        for &c in &b {
            if c == ' ' && last_was_opener {
                continue;
            }
            last_was_opener = OPENERS.contains(&c);
            d.push(c);
        }
        d.into_iter().collect()
    }
}

/// 统一入口。mode: "zh2ork"（默认）或 "ork2zh"。
pub fn run(engine: &Engine, text: &str, mode: &str) -> TransResult {
    let ork_mode = mode == "ork2zh" || mode == "orc2zh";
    let mut pieces: Vec<Piece> = vec![];
    let mut out_lines: Vec<String> = vec![];

    for line in text.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        if line.trim().is_empty() {
            out_lines.push(String::new());
            continue;
        }
        let mut parts: Vec<String> = vec![];
        for seg in split_segments(line) {
            let seg_pieces = if ork_mode {
                engine.ork2zh_translate(&seg)
            } else if seg.chars().any(is_cjk) {
                engine.zh_translate(&seg)
            } else {
                engine.latin_translate(&seg)
            };
            parts.push(Engine::join_pieces(&seg_pieces));
            pieces.extend(seg_pieces);
        }
        let joined = parts.iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join(" ");
        out_lines.push(Engine::cleanup_spaces(&joined));
    }

    let text_out = out_lines.join("\n").trim().to_string();
    // 英文中间层：中文词目的英文 gloss 优先，其次兽人语词的英文义
    let mut en_parts: Vec<String> = vec![];
    for p in &pieces {
        match p.kind {
            Kind::Symbol => {}
            Kind::Missing => en_parts.push(p.src.clone()),
            _ => {
                let g = engine
                    .zh2en
                    .get(&p.src)
                    .or_else(|| engine.en_lookup.get(&p.out.to_lowercase()));
                en_parts.push(g.cloned().unwrap_or_else(|| p.out.clone()));
            }
        }
    }
    let text_en = if ork_mode {
        String::new()
    } else {
        Engine::cleanup_spaces(&en_parts.join(" "))
    };
    let matched = pieces
        .iter()
        .filter(|p| matches!(p.kind, Kind::Semantic | Kind::OrkWord | Kind::EnFallback))
        .count();
    let missing = pieces.iter().filter(|p| p.kind == Kind::Missing).count();
    let coverage = if matched + missing > 0 {
        matched as f64 / (matched + missing) as f64
    } else {
        1.0
    };
    TransResult {
        mode: mode.to_string(),
        input: text.to_string(),
        text: text_out,
        text_en,
        pieces,
        matched,
        missing,
        coverage,
    }
}

/// CJK / 非 CJK 分段（对应旧版 SEG_RE）
fn split_segments(line: &str) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    let mut cur = String::new();
    let mut cur_is: Option<bool> = None;
    for c in line.chars() {
        let k = is_cjk(c);
        match cur_is {
            Some(p) if p == k => cur.push(c),
            _ => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                cur.push(c);
                cur_is = Some(k);
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out.retain(|s| !s.trim().is_empty());
    out
}