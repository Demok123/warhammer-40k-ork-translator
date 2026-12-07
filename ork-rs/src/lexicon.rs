//! 词典加载：lexicon_v2.json 内嵌进二进制。
use serde::Deserialize;

pub const LEXICON_JSON: &str = include_str!("../data/lexicon_v2.json");

#[derive(Debug, Clone, Deserialize)]
pub struct AlphabetEntry {
    pub rune: String,
    pub en: String,
    pub zh: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WordEntry {
    pub ork: String,
    pub en: String,
    #[serde(default)]
    pub zh: String,
    #[serde(default)]
    pub cat: Option<String>,
    #[serde(default)]
    pub freq: u32,
    #[serde(default)]
    pub examples: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ExamplePair {
    pub zh: String,
    pub ork: String,
    #[serde(default)]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ExampleLine {
    pub text: String,
    #[serde(default)]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Examples {
    #[serde(default)]
    pub zh2ork: Vec<ExamplePair>,
    #[serde(default)]
    pub ork2zh: Vec<ExampleLine>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Pattern {
    pub id: String,
    pub name: String,
    pub form: String,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub examples: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Lexicon {
    pub source: String,
    pub version: u32,
    pub stats: serde_json::Value,
    pub alphabet: Vec<AlphabetEntry>,
    pub words: Vec<WordEntry>,
    pub ch2ork: std::collections::HashMap<String, String>,
    pub ork2zh: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub drop_chars: Vec<String>,
    #[serde(default)]
    pub fallback_en: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub grammar: Vec<Pattern>,
    #[serde(default)]
    pub top_nps: Vec<serde_json::Value>,
    #[serde(default)]
    pub top_svos: Vec<serde_json::Value>,
    #[serde(default)]
    pub examples: Examples,
}

pub fn load() -> Lexicon {
    serde_json::from_str(LEXICON_JSON).expect("lexicon_v2.json 解析失败")
}