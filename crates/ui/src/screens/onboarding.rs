// SPDX-License-Identifier: GPL-3.0-or-later
//! Onboarding flow (M3-53, F17): a pure state machine — welcome → profile name → first
//! account → first transaction → done. First run is detected by the app shell
//! (M3-35 flag / empty registry); the flow never blocks the app (RULE-UX-001) — the
//! user can skip to the shell at any step.

use gpui_kit::base::v_flex;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};

use crate::i18n;

/// One onboarding step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Welcome / intro.
    Welcome,
    /// Create the first profile (name).
    Profile,
    /// Create the first account (name, currency).
    Account,
    /// Add the first transaction (quick-add mini).
    FirstTx,
    /// Done — enter the shell.
    Done,
}

impl Step {
    /// The next step, or `None` when done.
    pub fn next(self) -> Option<Step> {
        match self {
            Step::Welcome => Some(Step::Profile),
            Step::Profile => Some(Step::Account),
            Step::Account => Some(Step::FirstTx),
            Step::FirstTx => Some(Step::Done),
            Step::Done => None,
        }
    }
}

/// Pure onboarding state machine (unit-tested without a window).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingFlow {
    /// Current step.
    pub step: Step,
    /// Profile name entered.
    pub profile_name: String,
    /// First account name.
    pub account_name: String,
    /// First account currency (ISO).
    pub account_currency: String,
}

impl Default for OnboardingFlow {
    fn default() -> Self {
        Self {
            step: Step::Welcome,
            profile_name: String::new(),
            account_name: String::new(),
            account_currency: "RON".into(),
        }
    }
}

impl OnboardingFlow {
    /// Advance to the next step (no-op when done). Returns the new step.
    pub fn advance(&mut self) -> Step {
        if let Some(n) = self.step.next() {
            self.step = n;
        }
        self.step
    }

    /// Skip onboarding entirely → the shell (never blocked, RULE-UX-001).
    pub fn skip(&mut self) -> Step {
        self.step = Step::Done;
        self.step
    }

    /// Is the current step submittable (non-empty required field)?
    pub fn can_advance(&self) -> bool {
        match self.step {
            Step::Welcome | Step::FirstTx | Step::Done => true,
            Step::Profile => !self.profile_name.trim().is_empty(),
            Step::Account => {
                !self.account_name.trim().is_empty() && self.account_currency.len() == 3
            }
        }
    }
}

/// The onboarding view (thin projection over the flow).
pub struct OnboardingScreen {
    /// The pure flow state.
    pub flow: OnboardingFlow,
}

impl OnboardingScreen {
    /// A fresh onboarding flow.
    pub fn new() -> Self {
        Self {
            flow: OnboardingFlow::default(),
        }
    }
}

impl Default for OnboardingScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl Render for OnboardingScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (title_key, sub_key) = match self.flow.step {
            Step::Welcome => ("onboarding.welcome", "onboarding.step.welcome.sub"),
            Step::Profile => ("onboarding.create_profile", "onboarding.step.profile.sub"),
            Step::Account => (
                "onboarding.step.account.title",
                "onboarding.step.account.sub",
            ),
            Step::FirstTx => (
                "onboarding.step.first_tx.title",
                "onboarding.step.first_tx.sub",
            ),
            Step::Done => ("onboarding.done", "onboarding.step.done.sub"),
        };
        v_flex()
            .gap_3()
            .w_full()
            .p_6()
            .child(
                div()
                    .text_size(px(20.))
                    .text_color(theme.foreground)
                    .child(i18n::tr(cx, title_key)),
            )
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.muted_foreground)
                    .child(i18n::tr(cx, sub_key)),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(format!("step {:?}", self.flow.step))),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_walks_welcome_to_done() {
        let mut f = OnboardingFlow::default();
        assert_eq!(f.step, Step::Welcome);
        assert!(f.can_advance());
        assert_eq!(f.advance(), Step::Profile);
        assert!(!f.can_advance(), "profile name required");
        f.profile_name = "Personal".into();
        assert!(f.can_advance());
        assert_eq!(f.advance(), Step::Account);
        assert!(!f.can_advance(), "account name required");
        f.account_name = "Wallet".into();
        assert!(f.can_advance());
        assert_eq!(f.advance(), Step::FirstTx);
        assert_eq!(f.advance(), Step::Done);
        assert_eq!(f.advance(), Step::Done, "done is terminal");
    }

    #[test]
    fn skip_goes_straight_to_done() {
        let mut f = OnboardingFlow::default();
        assert_eq!(f.skip(), Step::Done);
    }
}
