use agent_core::model::Lang;
use agent_core::{DetectOptions, collect_snapshot, platform};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--launch") {
        let id = args.get(pos + 1).map(|s| s.as_str()).unwrap_or("");
        match platform::launch_agent(id) {
            Ok(()) => println!("{{\"ok\":true,\"launched\":\"{id}\"}}"),
            Err(e) => {
                println!("{{\"ok\":false,\"error\":{}}}", serde_json::json!(e));
                std::process::exit(1);
            }
        }
        return;
    }

    let mut opts = DetectOptions::default();
    if let Some(pos) = args.iter().position(|a| a == "--lang")
        && let Some(l) = args.get(pos + 1)
    {
        opts.lang = if l.eq_ignore_ascii_case("pt-br") || l.eq_ignore_ascii_case("pt") {
            Lang::PtBr
        } else {
            Lang::En
        };
    }

    let snap = collect_snapshot(&opts);
    println!(
        "{}",
        serde_json::to_string(&snap).unwrap_or_else(|_| "{\"ok\":false}".to_string())
    );
}
