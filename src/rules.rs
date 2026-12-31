use crate::model::{ExpiryRule, Note};

pub trait Expirable {
    fn is_expired(&self) -> bool;
    fn record_view(&mut self);
    fn status_label(&self) -> String;
}

impl Expirable for Note {
    fn is_expired(&self) -> bool {
        match self.rule {
            ExpiryRule::Views(v) => v == 0,
            ExpiryRule::Seconds(s) => self.created_at.elapsed().as_secs() >= s,
        }
    }

    fn record_view(&mut self) {
        if let ExpiryRule::Views(v) = self.rule {
            self.rule = ExpiryRule::Views(v.saturating_sub(1));
        }
    }

    fn status_label(&self) -> String {
        match self.rule {
            ExpiryRule::Views(v) => format!("{} views left", v),
            ExpiryRule::Seconds(s) => {
                let left = s.saturating_sub(self.created_at.elapsed().as_secs());
                format!("{}s left", left)
            }
        }
    }
}