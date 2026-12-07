//! CLI：ork-cli.exe --cli "文本" [--mode zh2ork|ork2zh] [--json]
use ork_translator::{lexicon::load, translate};

#[cfg(windows)]
extern "C" {
    fn SetConsoleOutputCP(cp: u32) -> i32;
}

fn main() {
    #[cfg(windows)]
    unsafe {
        SetConsoleOutputCP(65001);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        eprintln!("兽人语转换器 CLI v2.0");
        eprintln!("用法: ork-cli.exe --cli \"文本\" [--mode zh2ork|ork2zh] [--json]");
        eprintln!("  zh2ork (默认)  中文 → 兽人语（语义翻译）");
        eprintln!("  ork2zh         兽人语 → 中文");
        std::process::exit(if args.is_empty() { 1 } else { 0 });
    }

    let i = match args.iter().position(|a| a == "--cli") {
        Some(i) => i,
        None => {
            eprintln!("错误: 需要 --cli \"文本\"");
            std::process::exit(1);
        }
    };
    let text = args.get(i + 1).cloned().unwrap_or_default();

    let mut mode = "zh2ork".to_string();
    if let Some(j) = args.iter().position(|a| a == "--mode") {
        let m = args.get(j + 1).cloned().unwrap_or_default().to_lowercase();
        mode = match m.as_str() {
            "ork2zh" | "orc2zh" => "ork2zh".to_string(),
            "zh2orc" | "orc" | "dict" => "zh2ork".to_string(),
            _ => mode,
        };
    }
    let json = args.iter().any(|a| a == "--json");

    let lex = load();
    let engine = translate::Engine::build(&lex);
    let res = translate::run(&engine, &text, &mode);

    if json {
        println!("{}", serde_json::to_string(&res).unwrap());
    } else {
        println!("{}", res.text);
        eprintln!(
            "覆盖率 {:.0}% (意译 {} / 未收录 {})",
            res.coverage * 100.0,
            res.matched,
            res.missing
        );
    }
}