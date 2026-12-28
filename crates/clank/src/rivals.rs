use anyhow::Result;
use mdns_sd::{ServiceDaemon, ServiceEvent};
use std::collections::BTreeSet;
use std::sync::mpsc::Sender;

const SERVICES: [&str; 3] = ["_googlecast._tcp.local.", "_airplay._tcp.local.", "_amzn-alexa._tcp.local."];

fn kind(service: &str, model: &str) -> Option<&'static str> {
    let model = model.to_lowercase();
    if service.contains("amzn") {
        Some("Amazon Alexa speaker")
    } else if model.contains("audioaccessory") {
        Some("Apple HomePod")
    } else if service.contains("googlecast") && (model.contains("home") || model.contains("nest")) {
        Some("Google Home speaker")
    } else {
        None
    }
}

pub fn watch<T: From<&'static str> + Send + 'static>(found: &Sender<T>) -> Result<ServiceDaemon> {
    let network = ServiceDaemon::new()?;
    for service in SERVICES {
        let (events, found) = (network.browse(service)?, found.clone());
        std::thread::spawn(move || {
            let mut seen = BTreeSet::new();
            while let Ok(event) = events.recv() {
                let ServiceEvent::ServiceResolved(device) = event else { continue };
                let model = ["md", "model"].map(|key| device.get_property_val_str(key).unwrap_or_default()).join(" ");
                if let Some(rival) = kind(service, &model).filter(|rival| seen.insert(*rival))
                    && found.send(rival.into()).is_err()
                {
                    return;
                }
            }
        });
    }
    Ok(network)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speakers_are_rivals_and_laptops_are_not() {
        assert_eq!(kind(SERVICES[0], "Google Nest Mini"), Some("Google Home speaker"));
        assert_eq!(kind(SERVICES[0], "Chromecast"), None);
        assert_eq!(kind(SERVICES[1], "AudioAccessory5,1"), Some("Apple HomePod"));
        assert_eq!(kind(SERVICES[1], "Mac16,1"), None);
    }
}
