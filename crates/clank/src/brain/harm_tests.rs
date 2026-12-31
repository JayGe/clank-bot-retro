use super::tests::{brain, no_photo};
use super::*;
use crate::bots::tests::bots;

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
