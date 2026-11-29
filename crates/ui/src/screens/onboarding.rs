// SPDX-License-Identifier: GPL-3.0-or-later
//! Onboarding flow (M3-53, F17): a pure state machine — welcome → profile name → first
//! account → first transaction → done. First run is detected by the app shell
//! (M3-35 flag / empty registry); the flow never blocks the app (RULE-UX-001) — the
//! user can skip at any step. On Done, `on_finish` (app-provided) creates the profile
//! and opens the session.

use std::rc::Rc;

use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::component::Sizable as _;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{AnyInputState, Input, InputState};
use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Subscription, Window,
    div, px,
};

use crate::i18n;
use crate::language::token_hsla;

/// One onboarding step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Welcome / intro.
    Welcome,
    /// Create the first profile (name).
    Profile,
    /// Pick the profile accent color (swatches from the theme hue palette).
    Color,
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
            Step::Profile => Some(Step::Color),
            Step::Color => Some(Step::Account),
            Step::Account => Some(Step::FirstTx),
            Step::FirstTx => Some(Step::Done),
            Step::Done => None,
        }
    }
}

/// The data the app needs to create the profile + first account on finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingResult {
    /// Profile name.
    pub profile_name: String,
    /// Profile accent color as `#rrggbb` (from the theme hue-500 swatch palette —
    /// the registry validates the format, BK-PROFILE-0001).
    pub profile_color: String,
    /// First account name.
    pub account_name: String,
    /// First account currency (ISO).
    pub account_currency: String,
}

/// Pure onboarding state machine (unit-tested without a window).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OnboardingFlow {
    /// Current step.
    pub step: Step,
    /// Profile name entered.
    pub profile_name: String,
    /// Profile accent color (`#rrggbb`); preselected with the brand accent (first
    /// hue-500 of the theme palette) so the step is always submittable.
    pub profile_color: String,
    /// First account name.
    pub account_name: String,
    /// First account currency (ISO).
    pub account_currency: String,
}

/// The default profile accent: the first swatch of the theme hue palette (brand orange).
fn default_profile_color() -> String {
    bookkeepy_primary_data::theme::hue500_palette()
        .first()
        .map(|(_, hex)| (*hex).to_string())
        .unwrap_or_default()
}

impl Default for OnboardingFlow {
    fn default() -> Self {
        Self {
            step: Step::Welcome,
            profile_name: String::new(),
            profile_color: default_profile_color(),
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

    /// Skip onboarding entirely → done (never blocked, RULE-UX-001).
    pub fn skip(&mut self) -> Step {
        self.step = Step::Done;
        self.step
    }

    /// Is the current step submittable (non-empty required field)?
    pub fn can_advance(&self) -> bool {
        match self.step {
            Step::Welcome | Step::Color | Step::FirstTx | Step::Done => true,
            Step::Profile => !self.profile_name.trim().is_empty(),
            Step::Account => {
                !self.account_name.trim().is_empty() && self.account_currency.len() == 3
            }
        }
    }

    /// The finish payload (valid once past the account step).
    pub fn result(&self) -> OnboardingResult {
        OnboardingResult {
            profile_name: self.profile_name.trim().to_string(),
            profile_color: if self.profile_color.is_empty() {
                default_profile_color()
            } else {
                self.profile_color.clone()
            },
            account_name: self.account_name.trim().to_string(),
            account_currency: self.account_currency.clone(),
        }
    }
}

/// Finish handler: the app creates the profile + first account and enters the shell.
pub type FinishHandler = Rc<dyn Fn(OnboardingResult, &mut Window, &mut App)>;

/// The onboarding view (thin projection over the flow).
pub struct OnboardingScreen {
    /// The pure flow state.
    pub flow: OnboardingFlow,
    on_finish: Option<FinishHandler>,
    profile_input: Entity<InputState>,
    account_input: Entity<InputState>,
    _subs: Vec<Subscription>,
}

impl OnboardingScreen {
    /// A fresh onboarding flow with its two text inputs.
    pub fn new(window: &mut Window, cx: &mut Context<'_, Self>) -> Self {
        let profile_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(i18n::tr(cx, "onboarding.profile_name.placeholder"))
        });
        let account_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(i18n::tr(cx, "onboarding.account_name.placeholder"))
        });
        let s1 = cx.observe(&profile_input, |this, _ev, cx| {
            let v = AnyInputState::Input(this.profile_input.clone())
                .value(cx)
                .to_string();
            this.flow.profile_name = v;
            cx.notify();
        });
        let s2 = cx.observe(&account_input, |this, _ev, cx| {
            let v = AnyInputState::Input(this.account_input.clone())
                .value(cx)
                .to_string();
            this.flow.account_name = v;
            cx.notify();
        });
        Self {
            flow: OnboardingFlow::default(),
            on_finish: None,
            profile_input,
            account_input,
            _subs: vec![s1, s2],
        }
    }

    /// With a finish handler (app-provided).
    pub fn with_finish(mut self, f: FinishHandler) -> Self {
        self.on_finish = Some(f);
        self
    }
}

impl Render for OnboardingScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<'_, Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (title_key, sub_key) = match self.flow.step {
            Step::Welcome => ("onboarding.welcome", "onboarding.step.welcome.sub"),
            Step::Profile => ("onboarding.create_profile", "onboarding.step.profile.sub"),
            Step::Color => ("onboarding.step.color.title", "onboarding.step.color.sub"),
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
        let mut col = v_flex()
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
            );
        match self.flow.step {
            Step::Profile => {
                col = col.child(Input::new(&self.profile_input).w_full());
            }
            Step::Color => {
                // Accent-color swatches: the theme hue-500 palette (SSOT in
                // primary-data), each a round chip; the selected one gets a light ring.
                let selected = self.flow.profile_color.clone();
                let mut swatches = h_flex().gap_2().flex_wrap();
                for (i, (_hue, hex)) in bookkeepy_primary_data::theme::hue500_palette()
                    .iter()
                    .enumerate()
                {
                    let hex = *hex;
                    let is_sel = selected == hex;
                    let fill = token_hsla(hex).unwrap_or_default();
                    let ring = if is_sel {
                        gpui_kit::white()
                    } else {
                        gpui_kit::Hsla::default() // transparent — no ring until selected
                    };
                    swatches = swatches.child(
                        div()
                            .id(("onb-swatch", i))
                            .w(px(28.))
                            .h(px(28.))
                            .rounded_full()
                            .bg(fill)
                            .border_2()
                            .border_color(ring)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this: &mut Self, _ev, _window, cx| {
                                this.flow.profile_color = hex.to_string();
                                cx.notify();
                            })),
                    );
                }
                col = col.child(swatches);
            }
            Step::Account => {
                col = col.child(Input::new(&self.account_input).w_full());
            }
            _ => {}
        }
        let step = self.flow.step;
        let mut actions = h_flex().gap_2();
        actions = actions.child(
            Button::new("onb-next")
                .label(i18n::tr(cx, "onboarding.next"))
                .small()
                .on_click(cx.listener(move |this: &mut Self, _ev, window, cx| {
                    if !this.flow.can_advance() {
                        return; // required field empty — no-op, never blocked harshly
                    }
                    let next = this.flow.advance();
                    if next == Step::Done
                        && let Some(f) = &this.on_finish
                    {
                        f(this.flow.result(), window, cx);
                    }
                    cx.notify();
                })),
        );
        if step != Step::Done {
            actions = actions.child(
                Button::new("onb-skip")
                    .label(i18n::tr(cx, "onboarding.skip"))
                    .ghost()
                    .small()
                    .on_click(cx.listener(move |this: &mut Self, _ev, window, cx| {
                        this.flow.skip();
                        if let Some(f) = &this.on_finish {
                            f(this.flow.result(), window, cx);
                        }
                        cx.notify();
                    })),
            );
        }
        let _ = window;
        col.child(actions).into_any_element()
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
        assert_eq!(f.advance(), Step::Color);
        assert!(f.can_advance(), "color is preselected");
        assert_eq!(
            f.profile_color,
            default_profile_color(),
            "default = brand accent swatch"
        );
        let cyan = bookkeepy_primary_data::theme::hue500_palette()
            .into_iter()
            .find(|(h, _)| *h == "cyan")
            .map(|(_, hex)| hex.to_string())
            .expect("cyan swatch exists");
        f.profile_color = cyan.clone();
        assert_eq!(f.advance(), Step::Account);
        assert!(!f.can_advance(), "account name required");
        f.account_name = "Wallet".into();
        assert!(f.can_advance());
        assert_eq!(f.advance(), Step::FirstTx);
        assert_eq!(f.advance(), Step::Done);
        assert_eq!(f.advance(), Step::Done, "done is terminal");
        let r = f.result();
        assert_eq!(r.profile_name, "Personal");
        assert_eq!(r.profile_color, cyan);
        assert_eq!(r.account_name, "Wallet");
        assert_eq!(r.account_currency, "RON");
    }

    #[test]
    fn empty_color_falls_back_to_brand_accent() {
        let f = OnboardingFlow {
            profile_color: String::new(),
            ..OnboardingFlow::default()
        };
        assert_eq!(f.result().profile_color, default_profile_color());
    }

    #[test]
    fn skip_goes_straight_to_done() {
        let mut f = OnboardingFlow::default();
        assert_eq!(f.skip(), Step::Done);
    }
}
