use super::{Brain, Reply};
use crate::brain::company::without;
use crate::brain::topics::{asks_for_a_job, asks_to_remember, asks_to_turn_off, is_about_money, is_question, is_yes};
use std::time::{Duration, Instant};

pub(super) const SILENCE_RULE: &str = "\nThese words came right after your last answer, without your name, so they may not be meant for you. If they \
are television, radio, a phone call, or people talking to each other about something else, reply with only [silent]. If \
people talk about you, you may say one short line, but do nothing. If they go on with your talk, or ask you something, \
answer as always.";
const AN_OFFER_LASTS: Duration = Duration::from_secs(60);
const LONGEST_TASK: usize = 160;

pub(super) struct Offer {
    facts: Vec<String>,
    job: Option<(String, String)>,
    made: Instant,
}

fn words(text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    text.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty()).map(Into::into).collect()
}

impl Brain {
    pub fn offers_a_job(&self) -> bool {
        self.offer.as_ref().is_some_and(|offer| offer.job.is_some())
    }

    pub(super) fn accepted(&mut self, said: &str) -> Option<Reply> {
        let offer = self.offer.take()?;
        if self.with_stranger || offer.made.elapsed() > AN_OFFER_LASTS || !is_yes(said) {
            return None;
        }
        let mut reply = Reply { facts: offer.facts, job: offer.job, ..Reply::default() };
        reply.say("Good.");
        if !reply.facts.is_empty() {
            reply.say("I'll remember that.");
        }
        if reply.job.is_some() {
            reply.say("I'll pass that on.");
        }
        Some(reply)
    }

    pub(super) fn gate(&mut self, said: &str, looked: bool, reply: &mut Reply) {
        reply.keep_what_was_asked(said);
        self.keep_company_asked_for(said, reply);
        if looked {
            self.distrust_the_photo(said, reply);
        }
        self.refuse_strangers(said, reply);
        self.offer_what_nobody_asked_for(said, reply);
    }

    fn offer_what_nobody_asked_for(&mut self, said: &str, reply: &mut Reply) {
        if words(said).len() < 2 {
            reply.house.clear();
            reply.endings = without(&reply.endings, &["house"]);
        }
        if reply.off && !asks_to_turn_off(said) {
            reply.off = false;
            reply.endings = without(&reply.endings, &["off"]);
        }
        if reply.answers.is_some() && (is_question(said) || self.bots.just_asked().is_empty()) {
            reply.answers = None;
            reply.endings = without(&reply.endings, &["reply"]);
        }
        let known: Vec<_> = self.memory.facts().iter().map(|fact| words(fact)).collect();
        reply.facts.retain(|fact| !known.iter().any(|old| words(fact).iter().all(|word| old.contains(word))));
        let mut offer = Offer { facts: Vec::new(), job: None, made: Instant::now() };
        if !reply.facts.is_empty() && !asks_to_remember(said) {
            offer.facts = std::mem::take(&mut reply.facts);
            reply.endings = without(&reply.endings, &["remember"]);
        }
        let money = |(_, task): &(String, String)| is_about_money(said) || is_about_money(task);
        let asked = asks_for_a_job(said, &self.bots.names());
        offer.job = reply.job.take_if(|job| self.bots.known(&job.0).is_ok() && (!asked || money(job)));
        if let Some((bot, task)) = &offer.job {
            let task: String = task.trim_end_matches('.').chars().take(LONGEST_TASK).collect();
            reply.endings = without(&reply.endings, &["bot"]);
            reply.say(&format!("Shall I pass this to {bot}: {task}?"));
        } else if !offer.facts.is_empty() {
            reply.say("Want me to remember that?");
        }
        self.offer = (offer.job.is_some() || !offer.facts.is_empty()).then_some(offer);
    }
}
