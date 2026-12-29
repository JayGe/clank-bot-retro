use pretend::PretendBot;

#[path = "../tests/pretend/mod.rs"]
mod pretend;

fn main() -> anyhow::Result<()> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [port, clank, key_file] = words.as_slice() else {
        anyhow::bail!("give a port, Clank's address and the path of data/link-key.txt")
    };
    let clank_key = std::fs::read_to_string(key_file)?.trim().to_owned();
    let bot = PretendBot { key: "pretend".into(), clank: clank.clone(), clank_key };
    let _server = clank::bots::link::serve(vec![clank::bots::link::Door::private(port.parse()?, bot.routes())])?;
    println!("URL: http://127.0.0.1:{port}/routine\nKey: pretend\nPress Return to stop.");
    std::io::stdin().read_line(&mut String::new())?;
    Ok(())
}
