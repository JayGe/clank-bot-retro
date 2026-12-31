use super::{Brain, Reply, parse};
use crate::brain::company::without;
use crate::brain::thinking::{acts, with_note};
use anyhow::Result;
use jiff::ZonedDateTime;

pub(super) const NOTHING_FORGOTTEN: &str = "I haven't deleted anything. To do that, say \"forget\" and what.";
const ONLY_IF_ASKED: &str = "I won't do that unless you ask.";
const ONLY_WHAT_WAS_ASKED: &str = "I only did what you asked for.";

impl Reply {
    fn stands(&self, ending: &str) -> bool {
        match ending {
            "sleep" => self.sleep,
            "off" => self.off,
            "ai" => self.ai.is_some(),
            "ask" => self.asks.is_some(),
            "bot" => self.job.is_some(),
            "reply" => self.answers.is_some(),
            "call" => self.call.is_some(),
            "friend" => self.friend.is_some(),
            "watch" => self.watch.is_some(),
            "meet" => self.meets.is_some(),
            "forget" => self.forgets.is_some(),
            "place" => self.place.is_some(),
            "weather" => self.weather.is_some(),
            "house" => !self.house.is_empty(),
            "use" => !self.uses.is_empty(),
            "when" => !self.lookouts.is_empty(),
            "cancel" => !self.cancelled.is_empty(),
            "remember" | "maybe" => !self.facts.is_empty(),
            _ => true,
        }
    }

    pub(super) fn drop_undone_endings(&mut self) -> Vec<String> {
        let names = self.endings.split('[').skip(1).filter_map(|ending| ending.split([':', ']']).next());
        let undone: Vec<String> = names.filter(|name| !self.stands(name)).map(str::to_owned).collect();
        self.endings = without(&self.endings, &undone.iter().map(String::as_str).collect::<Vec<_>>());
        undone
    }
}

impl Brain {
    pub(super) fn take_back_what_nobody_asked(&self, said: &str, looked: bool, reply: &mut Reply) {
        let mut undone = reply.drop_undone_endings();
        if std::mem::take(&mut reply.look) && !looked && reply.skill.is_none() {
            undone.push("look".into());
        }
        if undone.iter().any(|name| name == "forget") {
            undone.retain(|name| name != "forget");
            if undone.is_empty() || looked || reply.text.ends_with('?') {
                return reply.say(NOTHING_FORGOTTEN);
            }
        }
        if undone.is_empty() || looked || reply.text.is_empty() || reply.text.ends_with('?') {
            return;
        }
        if acts(reply) {
            return reply.say(ONLY_WHAT_WAS_ASKED);
        }
        if reply.unsaid != reply.spoken {
            return reply.say(ONLY_IF_ASKED);
        }
        match self.think_again(said, reply, &undone.join(", ")) {
            Ok(again) if !again.text.is_empty() && !acts(&again) => {
                reply.replace(&again);
                reply.mood = again.mood;
            }
            _ => reply.say(ONLY_IF_ASKED),
        }
    }

    fn think_again(&self, said: &str, reply: &Reply, undone: &str) -> Result<Reply> {
        let note = format!(
            "(Added by your own program, not said by the person: you were about to answer \"{}\" and to do this: {undone}. They did not ask \
for that, so it is not done and won't be. Answer their words, which come after this note, once more, without promising or mentioning it, \
and write no endings.)",
            reply.text
        );
        let (now, turns) = (ZonedDateTime::now(), with_note(&self.question(said), &note));
        let raw = self.ais.first_answer(|one| one.ai.ask(&self.system(&now, one, false), &turns, None))?;
        Ok(parse(&raw))
    }
}
