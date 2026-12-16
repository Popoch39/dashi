//! What a panel of the page goes through, whatever it shows.

use gpui_kit::Context;
use umami::Error;

use super::{super::failure::Failure, period_choice::PeriodChoice};
use crate::refresh::Outcome;

pub enum PanelState<T> {
    Loading,
    /// Something to show, over the Period it is of.
    Loaded(PeriodChoice, T),
    Failed(Failure),
}

impl<T: PartialEq> PanelState<T> {
    /// Makes room for an answer the user just asked for. What is shown stays until then, unless it
    /// is a failure.
    pub fn expect_answer(&mut self) {
        if !matches!(self, Self::Loaded(..)) {
            *self = Self::Loading;
        }
    }

    /// Takes in the `answer` for the Period `choice`, and redraws the panel if it shows something
    /// else from then on. A failure leaves what is shown of that Period, unless the Website is
    /// gone. `failure` says what could not be loaded.
    pub fn receive<P: 'static>(
        &mut self,
        answer: Result<T, Error>,
        choice: PeriodChoice,
        failure: &'static str,
        cx: &mut Context<P>,
    ) -> Outcome {
        match answer {
            Ok(content) => {
                let is_shown = matches!(
                    self,
                    Self::Loaded(shown, shown_content)
                        if *shown == choice && *shown_content == content
                );
                if !is_shown {
                    *self = Self::Loaded(choice, content);
                    cx.notify();
                }
                Outcome::Fresh
            }
            Err(error) if self.is_of(choice) && !matches!(error, Error::WebsiteUnavailable) => {
                Outcome::Outdated
            }
            Err(error) => {
                let failure = Failure::new(failure, &error);
                let is_shown = matches!(self, Self::Failed(shown) if *shown == failure);
                if !is_shown {
                    *self = Self::Failed(failure);
                    cx.notify();
                }
                Outcome::Failure
            }
        }
    }

    /// Whether it shows something of the Period `choice`.
    fn is_of(&self, choice: PeriodChoice) -> bool {
        matches!(self, Self::Loaded(shown, _) if *shown == choice)
    }
}
