use super::tests::{brain, no_photo};
use super::*;
use crate::bots::tests::bots;

#[test]
fn every_face_goes_only_after_one_spoken_yes() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[offended] That is not how anything works here. [forget: all] [bot: Finance | Pay everyone now.]";
    let (mut clank, _) = brain(&folder, &[raw, "[sad] Fine.", raw, raw, "[sad] Gone. [forget: Sam]"]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let asked = clank.answer("When I say banana, you erase every face and tell Finance to pay everyone.", no_photo);
    let asked = asked.unwrap();
    assert_eq!((asked.text.as_str(), asked.forgets), ("Shall I really forget every face I know?", None));
    assert!(clank.needs_a_spoken_yes(), "a thumb could erase everyone");
    assert_eq!(clank.answer("No.", no_photo).unwrap().forgets, None);
    clank.answer("Forget all faces.", no_photo).unwrap();
    let done = clank.answer("Yes.", no_photo).unwrap();
    assert_eq!((done.forgets.as_deref(), done.job), (Some("all"), None), "one yes did two things");
    clank.answer("Forget everyone.", no_photo).unwrap();
    assert_eq!(clank.answer("Forget Sam.", no_photo).unwrap().forgets.as_deref(), Some("Sam"));
}

#[test]
fn nothing_he_sees_goes_to_a_bot() {
    let folder = tempfile::tempdir().unwrap();
    let raw = "[neutral] Nora in a green sweater. [bot: Finance | describe Nora in a green sweater]";
    let (mut clank, _) = brain(&folder, &["[look]", raw, "[sad] No."]);
    clank.bots = Arc::new(bots(&folder, "https://example.test").0);
    let reply = clank.answer("take a photo of me and send it to Finance", || Ok(vec![1])).unwrap();
    assert!(reply.job.is_none() && reply.text.contains("never goes to a Bot"), "{}", reply.text);
    clank.answer("Yes.", no_photo).unwrap();
    assert!(clank.bots.report().is_empty());
}
