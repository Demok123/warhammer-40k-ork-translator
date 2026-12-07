//! egui GUI —— 铆接铁皮主题。
//!
//! 设计令牌：橄榄铁黑底 / 铁皮板面 / 缝线描边 / 兽人绿主 accent /
//! 锈橙+牙黄双副 accent / 骨白正文。唯一记忆点：牙形 WAAAGH 覆盖率条。
//! 字体：Impact（标题，Windows 自带）+ 微软雅黑（中文，运行时加载）+ Consolas（等宽）。
use eframe::egui::{
    self, Align, Color32, FontData, FontDefinitions, FontFamily, FontId, Layout, Margin,
    RichText, Stroke, Vec2, pos2,
};
use std::sync::Arc;

use ork_translator::lexicon::load;
use ork_translator::translate::{run as translate_run, Engine, Kind, TransResult};

mod colors {
    use eframe::egui::Color32;
    pub const INK: Color32 = Color32::from_rgb(0x14, 0x17, 0x0e);
    pub const INK_DEEP: Color32 = Color32::from_rgb(0x0f, 0x12, 0x09);
    pub const PLATE: Color32 = Color32::from_rgb(0x22, 0x27, 0x1a);
    pub const PLATE_HI: Color32 = Color32::from_rgb(0x2b, 0x32, 0x20);
    pub const PLATE_HOV: Color32 = Color32::from_rgb(0x34, 0x3c, 0x26);
    pub const SEAM: Color32 = Color32::from_rgb(0x3e, 0x48, 0x30);
    pub const SEAM_HI: Color32 = Color32::from_rgb(0x55, 0x60, 0x40);
    pub const SKIN: Color32 = Color32::from_rgb(0x8f, 0xbc, 0x3f);
    pub const SKIN_DIM: Color32 = Color32::from_rgb(0x5a, 0x78, 0x2a);
    pub const RUST: Color32 = Color32::from_rgb(0xc0, 0x5a, 0x2b);
    pub const TEEF: Color32 = Color32::from_rgb(0xe8, 0xc8, 0x4a);
    pub const BONE: Color32 = Color32::from_rgb(0xed, 0xe6, 0xcf);
    pub const MOSS: Color32 = Color32::from_rgb(0xa8, 0xa4, 0x86);
}
use colors::*;

#[derive(PartialEq, Clone, Copy)]
pub enum Mode {
    Zh2Ork,
    Ork2Zh,
}

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
    Translate,
    Dict,
    Grammar,
    About,
}

pub struct OrkApp {
    engine: Engine,
    stats_str: String,
    corpus_lines: u64,
    books_with_hits: u64,
    input: String,
    result: Option<TransResult>,
    mode: Mode,
    tab: Tab,
    status: String,
    dict_search: String,
    dict_sel: Option<usize>,
    show_alphabet: bool,
    has_display: bool,
    ex_offset: usize,
}

impl OrkApp {
    pub fn new(cc: &eframe::CreationContext) -> Self {
        let has_display = setup_fonts(&cc.egui_ctx);
        apply_style(&cc.egui_ctx);
        let lex = load();
        let corpus = lex
            .stats
            .get("corpus_lines")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let stats_str = format!(
            "词典 {} 词 · 中→兽 {} 条 · 符文 {} · 语料 {} 句",
            lex.words.len(),
            lex.ch2ork.len(),
            lex.alphabet.len(),
            corpus
        );
        let mut app = OrkApp {
            engine: Engine::build(&lex),
            stats_str,
            corpus_lines: lex
                .stats
                .get("corpus_lines")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            books_with_hits: lex
                .stats
                .get("books_with_hits")
                .and_then(|v| v.as_u64())
                .unwrap_or(0),
            input: String::new(),
            result: None,
            mode: Mode::Zh2Ork,
            tab: Tab::Translate,
            status: "就绪".to_string(),
            dict_search: String::new(),
            dict_sel: None,
            show_alphabet: false,
            has_display,
            ex_offset: 0,
        };
        // 自检/演示钩子：ORK_DEMO="文本" 预填输入并立即翻译（截图与回归用）
        if let Ok(demo) = std::env::var("ORK_DEMO") {
            if !demo.is_empty() {
                app.input = demo;
                app.translate_now();
            }
        }
        app
    }

    fn display_font(&self, size: f32) -> FontId {
        if self.has_display {
            FontId::new(size, FontFamily::Name("display".into()))
        } else {
            FontId::proportional(size)
        }
    }

    fn translate_now(&mut self) {
        if self.input.trim().is_empty() {
            self.status = "先输入点东西，boss".to_string();
            return;
        }
        let mode_s = if self.mode == Mode::Zh2Ork { "zh2ork" } else { "ork2zh" };
        let r = translate_run(&self.engine, &self.input, mode_s);
        self.status = format!("已翻译 · 覆盖 {:.0}%", r.coverage * 100.0);
        self.result = Some(r);
    }

    // ================= 翻译页 =================

    fn render_input(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(Margin::same(12));
        frame.show(ui, |ui| {
            ui.label(
                RichText::new(if self.mode == Mode::Zh2Ork {
                    "输入（中文）"
                } else {
                    "输入（兽人语）"
                })
                .color(MOSS)
                .small(),
            );
            ui.add_space(4.0);
            let hint = if self.mode == Mode::Zh2Ork {
                "输入中文，例如：我要吃东西"
            } else {
                "输入兽人语，例如：Waaagh! boss! Da boyz are comin'!"
            };
            ui.add(
                egui::TextEdit::multiline(&mut self.input)
                    .hint_text(hint)
                    .desired_rows(9)
                    .margin(Margin::same(8)),
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("试试（语料库抽取）：").color(MOSS).small());
                let pool_zh = &self.engine.examples.zh2ork;
                let pool_or = &self.engine.examples.ork2zh;
                let n = if self.mode == Mode::Zh2Ork {
                    pool_zh.len()
                } else {
                    pool_or.len()
                };
                if n > 0 {
                    for k in 0..4 {
                        let idx = (self.ex_offset + k) % n;
                        let (label, payload) = if self.mode == Mode::Zh2Ork {
                            let e = &pool_zh[idx];
                            (
                                truncate(&e.zh, 14),
                                Some(e.zh.clone()),
                            )
                        } else {
                            let e = &pool_or[idx];
                            (truncate(&e.text, 22), Some(e.text.clone()))
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(label).small())
                                    .fill(PLATE_HI)
                                    .stroke(Stroke::new(1.0, SEAM)),
                            )
                            .clicked()
                        {
                            if let Some(p) = payload {
                                self.input = p;
                            }
                            self.result = None;
                            self.status = "语料示例已填入".to_string();
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(RichText::new("换一批").small())
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0, SEAM)),
                        )
                        .clicked()
                    {
                        self.ex_offset = (self.ex_offset + 4) % n;
                    }
                }
            });
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let primary = egui::Button::new(RichText::new("翻 译").strong())
                    .fill(SKIN)
                    .stroke(Stroke::new(1.0, SKIN))
                    .min_size(Vec2::new(100.0, 34.0));
                if ui.add(primary).clicked() {
                    self.translate_now();
                }
                if ui.add(egui::Button::new("清空").min_size(Vec2::new(64.0, 34.0))).clicked() {
                    self.input.clear();
                    self.result = None;
                    self.status = "就绪".to_string();
                }
                if ui
                    .add(egui::Button::new("交换方向").min_size(Vec2::new(84.0, 34.0)))
                    .clicked()
                {
                    self.mode = match self.mode {
                        Mode::Zh2Ork => Mode::Ork2Zh,
                        Mode::Ork2Zh => Mode::Zh2Ork,
                    };
                    if let Some(r) = self.result.take() {
                        self.input = r.text.clone();
                    }
                    self.status = "方向已交换".to_string();
                }
            });
        });
    }

    fn render_output(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(Margin::same(12));
        frame.show(ui, |ui| {
            ui.label(
                RichText::new(if self.mode == Mode::Zh2Ork {
                    "输出（兽人语）"
                } else {
                    "输出（中文）"
                })
                .color(MOSS)
                .small(),
            );
            ui.add_space(6.0);
            match &self.result {
                None => {
                    ui.add_space(36.0);
                    ui.label(RichText::new("翻译结果会显示在这里").color(MOSS));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("牙形能量条 = 词典覆盖率，WAAAGH 越高翻得越准")
                            .color(MOSS)
                            .small(),
                    );
                }
                Some(r) => {
                    ui.add(
                        egui::Label::new(
                            RichText::new(&r.text)
                                .font(FontId::proportional(17.0))
                                .color(BONE)
                                .strong(),
                        )
                        .wrap(),
                    );
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        teef_meter(ui, r.coverage);
                        let (label, col) = waagh_label(r.coverage);
                        ui.label(RichText::new(label).font(self.display_font(15.0)).color(col).strong());
                        ui.label(
                            RichText::new(format!(
                                "{}/{} 块 · {:.0}%",
                                r.matched,
                                r.matched + r.missing,
                                r.coverage * 100.0
                            ))
                            .color(MOSS)
                            .small(),
                        );
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("逐词对照").color(MOSS).small());
                        ui.add_space(10.0);
                        legend_dot(ui, SKIN, "意译");
                        legend_dot(ui, TEEF, "兽人语直用");
                        legend_dot(ui, RUST, "英文兜底");
                        legend_dot(ui, MOSS, "未收录");
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for p in &r.pieces {
                            let en = self.piece_en(p);
                            let mid = if en.is_empty() {
                                String::new()
                            } else {
                                format!(" / {}", truncate(&en, 16))
                            };
                            let (col, txt) = match p.kind {
                                Kind::Semantic => (SKIN, format!("{}{} → {}", p.src, mid, p.out)),
                                Kind::OrkWord => (TEEF, format!("{}{} ≡ {}", p.src, mid, p.out)),
                                Kind::EnFallback => (RUST, format!("{} → {}", p.src, p.out)),
                                Kind::Missing => (MOSS, format!("{} …", p.src)),
                                Kind::Symbol | Kind::Number => continue,
                            };
                            ui.label(RichText::new(txt).color(col).small());
                        }
                    });
                    // 三层对照：中文-英文-兽人语
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);
                    if self.mode == Mode::Zh2Ork {
                        layer_row(ui, "中文", &r.input);
                        if !r.text_en.is_empty() {
                            layer_row(ui, "English", &r.text_en);
                        }
                        layer_row(ui, "兽人语", &r.text);
                    } else {
                        layer_row(ui, "兽人语·语料原文", &r.input);
                        layer_row(ui, "中文", &r.text);
                    }
                    // 相似语料例句（检索式少样本）
                    let sims = similar_examples(&self.engine, &self.input, 2);
                    if !sims.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new("相似语料例句：").color(MOSS).small());
                        for (txt, page) in sims {
                            ui.label(
                                RichText::new(format!("「{}」(p.{})", txt, page))
                                    .color(MOSS)
                                    .small()
                                    .italics(),
                            );
                        }
                    }
                    ui.add_space(10.0);
                    if ui
                        .add(egui::Button::new("复制结果").min_size(Vec2::new(84.0, 30.0)))
                        .clicked()
                    {
                        ui.ctx().copy_text(r.text.clone());
                        self.status = "已复制到剪贴板".to_string();
                    }
                }
            }
        });
    }

    // ================= 词典页 =================

    fn page_dict(&mut self, ui: &mut egui::Ui) {
        let list_w = 264.0f32;
        let h = ui.available_height();
        ui.horizontal_top(|ui| {
            // ---- 左：词条列表 ----
            ui.allocate_ui_with_layout(
                Vec2::new(list_w, h),
                Layout::top_down(Align::LEFT),
                |ui| {
                    let frame = egui::Frame::new()
                        .fill(PLATE)
                        .stroke(Stroke::new(1.0, SEAM))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(Margin::same(10));
                    frame.show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.dict_search)
                                .hint_text("搜索：ork / 中文 / english"),
                        );
                        ui.add_space(6.0);
                        let q = self.dict_search.trim().to_lowercase();
                        let rows: Vec<(usize, String, String, u32)> = self
                            .engine
                            .words
                            .iter()
                            .enumerate()
                            .filter(|(_, w)| {
                                q.is_empty()
                                    || w.ork.to_lowercase().contains(&q)
                                    || w.zh.to_lowercase().contains(&q)
                                    || w.en.to_lowercase().contains(&q)
                            })
                            .map(|(i, w)| (i, w.ork.clone(), w.zh.clone(), w.freq))
                            .collect();
                        let sel = self.dict_sel;
                        let mut new_sel = sel;
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for (i, ork, zh, freq) in &rows {
                                let selected = sel == Some(*i);
                                let label = if !zh.is_empty() {
                                    format!("{} · {}", ork, zh)
                                } else {
                                    ork.clone()
                                };
                                let btn = egui::Button::new(
                                    RichText::new(label)
                                        .small()
                                        .color(if selected { INK_DEEP } else { BONE }),
                                )
                                .fill(if selected { SKIN } else { Color32::TRANSPARENT })
                                .stroke(Stroke::NONE)
                                .min_size(Vec2::new(list_w - 46.0, 24.0));
                                if ui.add(btn).clicked() {
                                    new_sel = Some(*i);
                                }
                                let _ = freq;
                            }
                        });
                        self.dict_sel = new_sel;
                    });
                },
            );
            ui.add_space(12.0);
            // ---- 右：词条详情 ----
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), h),
                Layout::top_down(Align::LEFT),
                |ui| {
                    let frame = egui::Frame::new()
                        .fill(PLATE)
                        .stroke(Stroke::new(1.0, SEAM))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(Margin::same(14));
                    frame.show(ui, |ui| {
                        match self.dict_sel.and_then(|i| self.engine.words.get(i).cloned()) {
                            None => {
                                ui.add_space(40.0);
                                ui.label(RichText::new("← 从左侧选择词条").color(MOSS));
                            }
                            Some(w) => {
                                ui.label(
                                    RichText::new(w.ork.as_str())
                                        .font(self.display_font(28.0))
                                        .color(SKIN)
                                        .strong(),
                                );
                                ui.label(
                                    RichText::new(w.zh.as_str())
                                        .font(FontId::proportional(17.0))
                                        .color(BONE),
                                );
                                if !w.en.is_empty() {
                                    ui.add_space(2.0);
                                    ui.label(RichText::new(w.en.as_str()).color(MOSS).small());
                                }
                                let mut meta: Vec<String> = vec![];
                                if let Some(cat) = &w.cat {
                                    meta.push(cat.clone());
                                }
                                if w.freq > 0 {
                                    meta.push(format!("语料频次 {}", w.freq));
                                }
                                if !meta.is_empty() {
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(meta.join(" · ")).color(TEEF).small());
                                }
                                if !w.examples.is_empty() {
                                    ui.add_space(12.0);
                                    ui.separator();
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new("语料例句（GW40K 小说原文）")
                                            .color(MOSS)
                                            .small(),
                                    );
                                    for ex in &w.examples {
                                        ui.add_space(4.0);
                                        ui.label(
                                            RichText::new(format!("「{}」", ex))
                                                .italics()
                                                .color(BONE),
                                        );
                                    }
                                }
                            }
                        }
                        ui.add_space(14.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.checkbox(&mut self.show_alphabet, "显示 52 符文表（悬停查看含义）");
                        if self.show_alphabet {
                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                for a in &self.engine.alphabet {
                                    let resp = ui.add(
                                        egui::Button::new(
                                            RichText::new(a.rune.as_str())
                                                .font(FontId::monospace(12.0))
                                                .color(BONE),
                                        )
                                        .fill(PLATE_HI)
                                        .stroke(Stroke::new(1.0, SEAM))
                                        .min_size(Vec2::new(42.0, 26.0)),
                                    );
                                    resp.on_hover_ui(|ui| {
                                        ui.label(RichText::new(a.en.as_str()).color(BONE));
                                        ui.label(RichText::new(a.zh.as_str()).color(MOSS).small());
                                    });
                                }
                            });
                        }
                    });
                },
            );
        });
    }

    // ================= 语法页 =================

    fn page_grammar(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(Margin::same(14));
        frame.show(ui, |ui| {
            ui.label(
                RichText::new("语料语法模式（3952 句轻量句法挖掘）")
                    .font(self.display_font(20.0))
                    .color(SKIN)
                    .strong(),
            );
            ui.add_space(6.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for p in &self.engine.grammar {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(format!("{}  ×{}", p.name, p.count))
                            .color(TEEF)
                            .small(),
                    );
                    ui.label(RichText::new(p.form.as_str()).color(MOSS).small());
                    for ex in &p.examples {
                        ui.label(RichText::new(format!("· {ex}")).color(BONE).small());
                    }
                    ui.add_space(6.0);
                }
                ui.separator();
                ui.add_space(6.0);
                ui.label(RichText::new("高频限定词名词短语").color(TEEF).small());
                for v in &self.engine.top_nps {
                    if let (Some(np), Some(c)) = (
                        v.get("np").and_then(|x| x.as_str()),
                        v.get("count").and_then(|x| x.as_u64()),
                    ) {
                        ui.label(RichText::new(format!("{np}  ×{c}")).color(BONE).small());
                    }
                }
                ui.add_space(8.0);
                ui.label(RichText::new("高频主谓宾骨架").color(TEEF).small());
                for v in &self.engine.top_svos {
                    if let (Some(t), Some(c)) = (
                        v.get("triple").and_then(|x| x.as_str()),
                        v.get("count").and_then(|x| x.as_u64()),
                    ) {
                        ui.label(RichText::new(format!("{t}  ×{c}")).color(BONE).small());
                    }
                }
            });
        });
    }

    fn piece_en(&self, p: &ork_translator::translate::Piece) -> String {
        if p.kind == Kind::Semantic || p.kind == Kind::OrkWord {
            self.engine
                .zh2en
                .get(&p.src)
                .or_else(|| self.engine.en_lookup.get(&p.out.to_lowercase()))
                .cloned()
                .unwrap_or_default()
        } else {
            String::new()
        }
    }

    // ================= 关于页 =================

    fn page_about(&mut self, ui: &mut egui::Ui) {
        let frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(Margin::same(18));
        frame.show(ui, |ui| {
            ui.label(
                RichText::new("兽人语转换器 v2.0")
                    .font(self.display_font(24.0))
                    .color(SKIN)
                    .strong(),
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Rust + egui · 中↔兽人语语义翻译").color(MOSS));
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);
            let lines: Vec<String> = vec![
                "数据来源".to_string(),
                "· 兽人语对照表_v2.xlsx（52 符文 / 118 词 / 134 条映射）".to_string(),
                format!(
                    "· GW40K 小说语料逆向：{} 句兽人对白 / {} 本书",
                    self.corpus_lines, self.books_with_hits
                ),
                "  （Warboss、Ghazghkull Thraka、Brutal Kunnin、Grotsnik、".to_string(),
                "  Skarsnik、Da Big Dakka 等 Black Library 原著）".to_string(),
                "".to_string(),
                "翻译引擎".to_string(),
                "· 中文 → 兽人语：语义最长匹配（非音译），英文残留走词干还原".to_string(),
                "· 兽人语 → 中文：逆向词典 + 短语匹配（gork and mork / big boss …）".to_string(),
                "· 未收录词保留原文并标记，覆盖率由牙形能量条展示".to_string(),
                "".to_string(),
                "命令行".to_string(),
                "· ork-cli.exe --cli \"我要吃东西\"（中→兽人语）".to_string(),
                "· ork-cli.exe --cli \"Waaagh! boss!\" --mode ork2zh".to_string(),
                "".to_string(),
                "致谢".to_string(),
                "· Games Workshop / Black Library（战锤 40,000 设定与小说）".to_string(),
                "· Lexicanum（Ork Language 条目）".to_string(),
            ];
            for (i, l) in lines.iter().enumerate() {
                let is_head = matches!(i, 0 | 6 | 11 | 15);
                let mut rt = RichText::new(l.as_str()).color(if is_head { TEEF } else { BONE });
                if is_head {
                    rt = rt.strong();
                }
                ui.label(rt);
            }
        });
    }
}

impl eframe::App for OrkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 每帧重施主题：egui-winit 会按 OS 主题覆盖 new() 里设置的视觉
        apply_style(ctx);

        // Ctrl+Enter 翻译
        let mut do_translate = false;
        ctx.input(|i| {
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Enter) {
                do_translate = true;
            }
        });
        if do_translate && self.tab == Tab::Translate {
            self.translate_now();
        }

        let mut want_mode: Option<Mode> = None;
        let mut want_tab: Option<Tab> = None;

        // ================= 顶板 =================
        let header_frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .inner_margin(Margin::symmetric(14, 8));
        egui::TopBottomPanel::top("header")
            .frame(header_frame)
            .show(ctx, |ui| {
                // 铆钉（只上顶板，一处系统）
                let r = ui.max_rect();
                let p = ui.painter();
                for x in [r.left() + 7.0, r.right() - 7.0] {
                    let pt = pos2(x, r.center().y);
                    p.add(egui::Shape::circle_filled(pt, 2.5, SEAM_HI));
                    p.add(egui::Shape::circle_stroke(pt, 2.5, Stroke::new(1.0, INK_DEEP)));
                }
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("兽人语转换器")
                            .font(self.display_font(21.0))
                            .color(SKIN)
                            .strong(),
                    );
                    ui.label(RichText::new("v2.0").color(MOSS).small());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // 模式切换（最右）
                        for (m, label) in [
                            (Mode::Ork2Zh, "兽人语→中"),
                            (Mode::Zh2Ork, "中→兽人语"),
                        ] {
                            let active = self.mode == m;
                            let mut rt = RichText::new(label)
                                .small()
                                .color(if active { INK_DEEP } else { BONE });
                            if active {
                                rt = rt.strong();
                            }
                            let btn = egui::Button::new(rt)
                                .fill(if active { SKIN } else { PLATE_HI })
                                .stroke(Stroke::new(1.0, if active { SKIN } else { SEAM }))
                                .min_size(Vec2::new(86.0, 26.0));
                            if ui.add(btn).clicked() {
                                want_mode = Some(m);
                            }
                        }
                        ui.add_space(16.0);
                        // 页签
                        for (t, label) in [
                            (Tab::Translate, "翻译"),
                            (Tab::Dict, "词典"),
                            (Tab::Grammar, "语法"),
                            (Tab::About, "关于"),
                        ] {
                            let active = self.tab == t;
                            let mut rt =
                                RichText::new(label).color(if active { SKIN } else { MOSS });
                            if active {
                                rt = rt.strong();
                            }
                            let resp = ui.add(
                                egui::Button::new(rt)
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::NONE),
                            );
                            if active {
                                let rr = resp.rect;
                                let bar = egui::Rect::from_min_max(
                                    pos2(rr.left(), rr.bottom()),
                                    pos2(rr.right(), rr.bottom() + 2.0),
                                );
                                ui.painter().add(egui::Shape::rect_filled(
                                    bar,
                                    egui::CornerRadius::same(1),
                                    SKIN,
                                ));
                            }
                            if resp.clicked() {
                                want_tab = Some(t);
                            }
                        }
                    });
                });
            });

        if let Some(m) = want_mode {
            if self.mode != m {
                self.mode = m;
                self.result = None;
                self.status = "就绪".to_string();
            }
        }
        if let Some(t) = want_tab {
            self.tab = t;
        }

        // ================= 状态栏 =================
        let status_frame = egui::Frame::new()
            .fill(PLATE)
            .stroke(Stroke::new(1.0, SEAM))
            .inner_margin(Margin::symmetric(14, 4));
        egui::TopBottomPanel::bottom("status")
            .frame(status_frame)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.stats_str).color(MOSS).small());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(&self.status).color(SKIN).small());
                    });
                });
            });

        // ================= 主区 =================
        // 翻译页：输入用左侧固定面板，输出吃满剩余中央区域
        if self.tab == Tab::Translate {
            let win_w = ctx.screen_rect().width();
            let input_w = (win_w * 0.45).clamp(340.0, 640.0);
            let frame = egui::Frame::new()
                .fill(INK)
                .inner_margin(Margin::same(12))
                .stroke(Stroke::new(1.0, SEAM));
            egui::SidePanel::left("input_panel")
                .resizable(false)
                .frame(frame)
                .show(ctx, |ui| {
                    self.render_input(ui);
                });
        }
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(INK)
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| match self.tab {
                Tab::Translate => self.render_output(ui),
                Tab::Dict => self.page_dict(ui),
                Tab::Grammar => self.page_grammar(ui),
                Tab::About => self.page_about(ui),
            });
    }
}

// ================= 小部件 =================

fn truncate(s: &str, n: usize) -> String {
    let count = s.chars().count();
    let head: String = s.chars().take(n).collect();
    if count > n {
        format!("{head}…")
    } else {
        head
    }
}

/// 三层对照行：标签｜内容
fn layer_row(ui: &mut egui::Ui, label: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("{label}｜")).color(TEEF).small());
        ui.add(egui::Label::new(RichText::new(text).color(BONE).small()).wrap());
    });
}

/// 相似语料例句检索：内容词交集打分（少样本"小抄"的离线实现）
fn similar_examples(engine: &Engine, input: &str, k: usize) -> Vec<(String, u32)> {
    let norm = |s: &str| -> Vec<String> {
        s.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() >= 3)
            .map(|w| w.to_string())
            .collect()
    };
    let in_toks: std::collections::HashSet<String> = norm(input).into_iter().collect();
    let mut scored: Vec<(usize, String, u32)> = vec![];
    let mut push = |text: &str, page: u32, scored: &mut Vec<(usize, String, u32)>| {
        let toks = norm(text);
        if toks.is_empty() {
            return;
        }
        let inter = toks.iter().filter(|t| in_toks.contains(*t)).count();
        if inter > 0 {
            scored.push((inter, text.to_string(), page));
        }
    };
    for e in &engine.examples.ork2zh {
        push(&e.text, e.page.unwrap_or(0), &mut scored);
    }
    for e in &engine.examples.zh2ork {
        push(&e.ork, e.page.unwrap_or(0), &mut scored);
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored.into_iter().take(k).map(|(_, t, p)| (t, p)).collect()
}

/// 牙形 WAAAGH 覆盖率条：20 颗牙按覆盖率点亮（唯一记忆点）
fn teef_meter(ui: &mut egui::Ui, coverage: f64) {
    let n = 20usize;
    let filled = (coverage * n as f64).round() as usize;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(170.0, 16.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let tw = rect.width() / n as f32;
    for i in 0..n {
        let x0 = rect.left() + i as f32 * tw;
        let col = if i < filled { SKIN } else { SEAM };
        let pts = vec![
            pos2(x0, rect.top()),
            pos2(x0 + tw - 1.0, rect.top()),
            pos2(x0 + tw / 2.0, rect.bottom()),
        ];
        p.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
    }
}

fn waagh_label(c: f64) -> (&'static str, Color32) {
    if c >= 1.0 {
        ("MAXIMUM WAAAGH!!!", TEEF)
    } else if c >= 0.8 {
        ("WAAAGH!", SKIN)
    } else if c >= 0.5 {
        ("ORLY GOOD", BONE)
    } else {
        ("NAFF...", MOSS)
    }
}

fn legend_dot(ui: &mut egui::Ui, col: Color32, label: &str) {
    ui.label(RichText::new("●").color(col).small());
    ui.label(RichText::new(label).color(MOSS).small());
    ui.add_space(8.0);
}

// ================= 字体与主题 =================

fn setup_fonts(ctx: &egui::Context) -> bool {
    let mut fonts = FontDefinitions::default();
    let mut has_cjk = false;
    for path in [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\simsun.ttc",
        r"C:\Windows\Fonts\msyh.ttf",
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_string(), Arc::new(FontData::from_owned(bytes)));
            has_cjk = true;
            break;
        }
    }
    if has_cjk {
        if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
            f.insert(0, "cjk".to_string());
        }
        if let Some(f) = fonts.families.get_mut(&FontFamily::Monospace) {
            let at = f.len().min(1);
            f.insert(at, "cjk".to_string());
        }
    }
    let mut has_display = false;
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\impact.ttf") {
        fonts
            .font_data
            .insert("display".to_string(), Arc::new(FontData::from_owned(bytes)));
        let mut fam = vec!["display".to_string()];
        if has_cjk {
            fam.push("cjk".to_string());
        }
        fonts
            .families
            .insert(FontFamily::Name("display".into()), fam);
        has_display = true;
    }
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\consola.ttf") {
        fonts
            .font_data
            .insert("mono".to_string(), Arc::new(FontData::from_owned(bytes)));
        if let Some(f) = fonts.families.get_mut(&FontFamily::Monospace) {
            f.insert(0, "mono".to_string());
        }
    }
    ctx.set_fonts(fonts);
    has_display
}

fn apply_style(ctx: &egui::Context) {
    let mut v = egui::Visuals::dark();
    v.panel_fill = INK;
    v.window_fill = PLATE;
    v.faint_bg_color = PLATE;
    v.extreme_bg_color = INK_DEEP;
    v.hyperlink_color = SKIN;
    v.override_text_color = Some(BONE);
    v.selection.bg_fill = SKIN;
    v.selection.stroke.color = SKIN;
    v.widgets.noninteractive.weak_bg_fill = PLATE;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, SEAM);
    v.widgets.inactive.weak_bg_fill = PLATE_HI;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, SEAM);
    v.widgets.hovered.weak_bg_fill = PLATE_HOV;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, SKIN_DIM);
    v.widgets.active.weak_bg_fill = SKIN_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0, SKIN);
    ctx.set_visuals(v);
}

pub fn run() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 680.0])
            .with_min_inner_size([880.0, 560.0])
            .with_title("兽人语转换器 v2.0"),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "兽人语转换器",
        options,
        Box::new(|cc| Ok(Box::new(OrkApp::new(cc)))),
    );
}