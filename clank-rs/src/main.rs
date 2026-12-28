use anyhow::{Context, Result};
use clank::bots::{Bots, Web};
use clank::brain::{self, Brain};
use clank::camera::{Camera, Lens, to_jpeg};
use clank::config::Config;
use clank::ears::Whisper;
use clank::link::{self, Card};
use clank::memory::Memory;
use clank::robot::{Robot, Shared};
use clank::voice::Speaker;
use clank::{checkup, motors, rivals, store, window};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, mpsc::channel};

const HELP: &str = "clank                           start Clank in a window
clank --screen                  show only the face, as on the robot
clank ask WORDS                 ask one question in text
clank notify TITLE TEXT [loud]  show a card on a running Clank
clank check                     test every part, one by one
clank motors try                move the head a little each way and watch the button
clank motors update             get the motor board ready for a new program
clank bots                      list your Grok Bots and their jobs
clank bots try NAME             send a Bot a harmless test job
clank link                      open a public address so Bots can answer, until you press Control-C";

fn bots(config: &Config) -> Result<Arc<Bots>> {
    Ok(Arc::new(Bots::open(config.bots.clone(), Box::new(Web), config.data("jobs.json"))?))
}

fn brain(config: &Config, bots: Arc<Bots>) -> Result<Brain> {
    let character = std::fs::read_to_string(config.home.join("character.md")).context("character.md is missing")?;
    Ok(Brain { ai: brain::choose(config), memory: Memory::open(config.data("memory.json"))?, bots, character })
}

fn lens(config: &Config) -> Lens {
    Lens { flipped: config.camera_flipped }
}

fn start(config: &Config, whole_robot: bool) -> Result<()> {
    let (events, waiting) = channel();
    let bots = bots(config)?;
    let brain = brain(config, bots.clone())?;
    println!("Clank is using {}. Grok Bots: {}.", brain.ai.model(), listed(&bots));
    let shared = Arc::new(Shared::new(bots, events.clone()));
    let key = store::secret(&config.data("link-key.txt"))?;
    let _doors = link::serve(vec![
        (config.port, link::for_this_computer(shared.clone())),
        (config.link_port, link::for_bots(shared.clone(), &key)),
    ])?;
    let _lookout = if config.rivals { Some(rivals::watch(&events)?) } else { None };
    let robot = Robot {
        brain,
        ears: Box::new(Whisper::new(config)),
        voice: Box::new(Speaker::new(config)),
        camera: Box::new(lens(config)),
        shared: shared.clone(),
        chimes: true,
        follow: config.follow,
    };
    let working = std::thread::spawn(move || robot.run(&waiting));
    let shown = window::show(&shared, config, whole_robot);
    shared.quit();
    working.join().map_err(|_| anyhow::anyhow!("Clank stopped unexpectedly"))?;
    shown
}

fn listed(bots: &Bots) -> String {
    let names = bots.names();
    if names.is_empty() { "none yet".into() } else { names.join(", ") }
}

fn ask(config: &Config, words: &str) -> Result<()> {
    let reply = brain(config, bots(config)?)?.answer(words, || to_jpeg(&lens(config).photo()?))?;
    println!("[{}] {}", reply.mood.word(), reply.text);
    Ok(())
}

fn notify(config: &Config, title: &str, text: &str, aloud: bool) -> Result<()> {
    let card = Card { title: title.into(), text: text.into(), aloud };
    let url = format!("http://127.0.0.1:{}/notify", config.port);
    ureq::post(url).send_json(&card).context("Clank isn't running")?;
    Ok(())
}

fn copy_key(key: &str) -> Result<&'static str> {
    if cfg!(target_os = "macos") {
        let mut clipboard = Command::new("pbcopy").stdin(Stdio::piped()).spawn()?;
        clipboard.stdin.take().context("no clipboard")?.write_all(format!("Bearer {key}").as_bytes())?;
        clipboard.wait()?;
        return Ok("copied to your clipboard; paste it there");
    }
    Ok("the word Bearer, a space, then the key in data/link-key.txt")
}

fn open_link(config: &Config) -> Result<()> {
    let target = format!("http://127.0.0.1:{}", config.link_port);
    let mut tunnel = Command::new("cloudflared")
        .args(["tunnel", "--url", &target])
        .stderr(Stdio::piped())
        .spawn()
        .context("cloudflared is missing. Install it with: brew install cloudflared")?;
    let lines = BufReader::new(tunnel.stderr.take().context("cloudflared says nothing")?).lines();
    for line in lines.map_while(Result::ok) {
        let address =
            line.split_whitespace().find(|word| word.starts_with("https://") && word.ends_with(".trycloudflare.com"));
        if let Some(address) = address {
            let key = copy_key(&store::secret(&config.data("link-key.txt"))?)?;
            println!("In the Grok app: Connect apps, Add a custom connector, Remote HTTPS.\n");
            println!(
                "  Name          clank\n  Server URL    {address}/mcp\n  HTTP header   Authorization\n  Its value     {key}\n"
            );
            println!("Keep this open. Anyone with the key can put messages on Clank's screen. Control-C closes it.");
        }
    }
    tunnel.wait()?;
    Ok(())
}

fn show_bots(config: &Config) -> Result<()> {
    let bots = bots(config)?;
    println!(
        "Connected: {}\nJobs:{}",
        listed(&bots),
        Some(bots.report()).filter(|jobs| !jobs.is_empty()).unwrap_or(" none".into())
    );
    Ok(())
}

fn try_bot(config: &Config, name: &str) -> Result<()> {
    let bots = bots(config)?;
    anyhow::ensure!(bots.names().contains(&name), "there is no Bot called {name}. Connected: {}", listed(&bots));
    bots.send(name, "This is a connection test. Do no other work. Answer with one friendly sentence.")?;
    println!("{name} accepted the test. Its answer should appear on Clank's screen if the link is open.");
    Ok(())
}

fn main() -> Result<()> {
    let home = std::env::var_os("CLANK_HOME").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")), PathBuf::from);
    let config = Config::load(&home);
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [] => start(&config, true),
        ["--screen"] => start(&config, false),
        ["ask", words @ ..] if !words.is_empty() => ask(&config, &words.join(" ")),
        ["notify", title, text] => notify(&config, title, text, false),
        ["notify", title, text, "loud"] => notify(&config, title, text, true),
        ["check"] => {
            checkup::run(&config);
            Ok(())
        }
        ["motors", "try"] => motors::exercise(config.neck),
        ["motors", "update"] => motors::prepare_update(),
        ["bots"] => show_bots(&config),
        ["bots", "try", name @ ..] if !name.is_empty() => try_bot(&config, &name.join(" ")),
        ["link"] => open_link(&config),
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}
