use crate::phone::Inbox;
use crate::state::Card;
use anyhow::{Context, Result};
use bluer::adv::{Advertisement, AdvertisementHandle, Type};
use bluer::agent::{Agent, ReqError};
use bluer::gatt::remote::{Characteristic, CharacteristicWriteRequest};
use bluer::gatt::{CharacteristicReader, WriteOp};
use bluer::{Adapter, Device, Session, Uuid};
use std::time::Duration;
use tokio::time::{Instant, sleep, sleep_until, timeout};

const NOTIFICATIONS: Uuid = Uuid::from_u128(0x7905f431_b5ce_4e99_a40f_4b1e122d00d0);
const NEWS: Uuid = Uuid::from_u128(0x9fbf120d_6301_42d9_8c58_25e699a21dbd);
const REQUESTS: Uuid = Uuid::from_u128(0x69d1d8f3_45e1_49a8_9821_9bbdfdaad9d9);
const ANSWERS: Uuid = Uuid::from_u128(0x22eac6e9_24d6_4bb5_be44_b36ace7c7bfb);
const LOOK_AGAIN: Duration = Duration::from_secs(20);
const ANSWER_WITHIN: Duration = Duration::from_secs(5);
const PAIR_WITHIN: Duration = Duration::from_secs(180);

async fn adapter() -> Result<(Session, Adapter)> {
    let session = Session::new().await?;
    let adapter = session.default_adapter().await?;
    adapter.set_powered(true).await?;
    Ok((session, adapter))
}

async fn invite(adapter: &Adapter, name: &str) -> Result<AdvertisementHandle> {
    let invitation = Advertisement {
        advertisement_type: Type::Peripheral,
        solicit_uuids: [NOTIFICATIONS].into(),
        discoverable: Some(true),
        local_name: Some(name.into()),
        ..Advertisement::default()
    };
    Ok(adapter.advertise(invitation).await?)
}

fn short(name: &str) -> String {
    let short: String = name.chars().filter(char::is_ascii).take(8).collect();
    if short.trim().is_empty() { "Clank".into() } else { short }
}

async fn paired_phone(adapter: &Adapter) -> Result<Option<Device>> {
    for address in adapter.device_addresses().await? {
        let device = adapter.device(address)?;
        let known = device.uuids().await?.unwrap_or_default();
        if device.is_paired().await? && known.contains(&NOTIFICATIONS) {
            return Ok(Some(device));
        }
    }
    Ok(None)
}

async fn part(device: &Device, wanted: Uuid) -> Result<Characteristic> {
    for service in device.services().await? {
        if service.uuid().await? != NOTIFICATIONS {
            continue;
        }
        for part in service.characteristics().await? {
            if part.uuid().await? == wanted {
                return Ok(part);
            }
        }
    }
    anyhow::bail!("the phone doesn't share its notifications")
}

async fn heard(from: &CharacteristicReader) -> Result<Vec<u8>> {
    let words = from.recv().await?;
    anyhow::ensure!(!words.is_empty(), "the phone went away");
    Ok(words)
}

async fn listen(device: &Device, show: &impl Fn(Card)) -> Result<()> {
    let requests = part(device, REQUESTS).await?;
    let answers = part(device, ANSWERS).await?.notify_io().await?;
    let news = part(device, NEWS).await?.notify_io().await?;
    let with_reply = CharacteristicWriteRequest { op_type: WriteOp::Request, ..CharacteristicWriteRequest::default() };
    let mut inbox = Inbox::default();
    let mut limit = Instant::now();
    loop {
        if let Some(request) = inbox.request() {
            limit = Instant::now() + ANSWER_WITHIN;
            if let Err(problem) = requests.write_ext(&request, &with_reply).await {
                eprintln!("phone: {problem}");
                inbox.give_up().into_iter().for_each(show);
                continue;
            }
        }
        let card = tokio::select! {
            packet = heard(&news) => {
                inbox.news(&packet?);
                None
            }
            piece = heard(&answers) => inbox.piece(&piece?),
            () = sleep_until(limit), if inbox.is_waiting() => inbox.give_up(),
        };
        card.into_iter().for_each(show);
    }
}

async fn follow(name: &str, show: &impl Fn(Card)) -> Result<()> {
    let (_session, adapter) = adapter().await?;
    let mut invitation = None;
    let mut problems = String::new();
    loop {
        if let Some(phone) = paired_phone(&adapter).await? {
            if invitation.is_none() {
                invitation = Some(invite(&adapter, name).await?);
            }
            if phone.is_connected().await?
                && let Err(problem) = listen(&phone, show).await
            {
                let problem = format!("{problem:#}");
                if problem != problems {
                    eprintln!("phone: {problem}");
                    problems = problem;
                }
            }
        } else {
            invitation = None;
        }
        sleep(LOOK_AGAIN).await;
    }
}

pub fn watch(runtime: &tokio::runtime::Runtime, name: String, show: impl Fn(Card) + Send + Sync + 'static) {
    runtime.spawn(async move {
        let mut before = String::new();
        while let Err(problem) = follow(&short(&name), &show).await {
            let problem = format!("{problem:#}");
            if problem != before {
                eprintln!("Clank can't show phone notifications: {problem}");
                before = problem;
            }
            sleep(LOOK_AGAIN).await;
        }
    });
}

async fn is_same_code(code: u32) -> Result<(), ReqError> {
    println!("\nYour iPhone shows a code. Is it {code:06}? Type y or n, then press Return.");
    let answer = tokio::task::spawn_blocking(|| std::io::stdin().lines().next()).await;
    let said_yes = matches!(answer, Ok(Some(Ok(answer))) if answer.trim().eq_ignore_ascii_case("y"));
    if said_yes { Ok(()) } else { Err(ReqError::Rejected) }
}

async fn meet(name: &str) -> Result<()> {
    let (session, adapter) = adapter().await.context("this needs a Raspberry Pi with Bluetooth on")?;
    let agent = Agent {
        request_default: true,
        request_confirmation: Some(Box::new(|asked| Box::pin(is_same_code(asked.passkey)))),
        ..Agent::default()
    };
    while let Some(old) = paired_phone(&adapter).await? {
        adapter.remove_device(old.address()).await?;
    }
    let _agent = session.register_agent(agent).await?;
    let _invitation = invite(&adapter, name).await?;
    adapter.set_pairable(true).await?;
    println!("On your iPhone, open Settings, Bluetooth and tap {name}. You have three minutes.");
    let found = timeout(PAIR_WITHIN, async {
        loop {
            if let Some(phone) = paired_phone(&adapter).await? {
                return anyhow::Ok(phone);
            }
            sleep(Duration::from_secs(1)).await;
        }
    })
    .await;
    adapter.set_pairable(false).await?;
    found.context("no iPhone was paired")??.set_trusted(true).await?;
    println!(
        "\nPaired. On the iPhone, tap the i next to {name} and switch on Share System Notifications.\n\
         New notifications now appear on his screen. To stop it, choose Forget This Device there."
    );
    Ok(())
}

pub fn pair(name: &str) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let met = runtime.block_on(meet(&short(name)));
    runtime.shutdown_background();
    met
}
