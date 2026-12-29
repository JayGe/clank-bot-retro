use crate::brain::ai::Ai;
use crate::brain::memory::Turn;
use anyhow::Result;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

enum News {
    SoFar(String),
    Whole(Result<String>),
}

pub struct Ahead {
    model: String,
    turns: Vec<Turn>,
    news: Receiver<News>,
}

impl Ahead {
    pub fn start(ai: Arc<dyn Ai>, system: String, turns: Vec<Turn>) -> Self {
        let (tell, news) = channel();
        let (model, asked) = (ai.model().to_owned(), turns.clone());
        std::thread::spawn(move || {
            let whole = ai.ask_aloud(&system, &asked, None, &mut |so_far| {
                let _ = tell.send(News::SoFar(so_far.into()));
            });
            let _ = tell.send(News::Whole(whole));
        });
        Self { model, turns, news }
    }

    pub fn answers(&self, model: &str, turns: &[Turn]) -> bool {
        self.model == model && self.turns == turns
    }

    pub fn finish(self, hear: &mut dyn FnMut(&str)) -> Result<String> {
        loop {
            match self.news.recv()? {
                News::SoFar(so_far) => hear(&so_far),
                News::Whole(whole) => return whole,
            }
        }
    }
}
