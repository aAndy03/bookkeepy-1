// SPDX-License-Identifier: GPL-3.0-or-later
//! App screens (M3-D, Atomic Design "templates" layer — owner note: the T1/T2/T4 board
//! templates and the board canvas are NOT designed; these are the real app screens).
//! Pattern (M3-26 testkit): each screen has a PURE presenter (state + events, unit
//! tested without a window) and a thin `Render` view over the widget layer. Data flows
//! through `bookkeepy-app-services::api` only (RULE-UI-004).

pub mod account_form;
pub mod accounts;
pub mod empty;
pub mod onboarding;
pub mod quick_add;
pub mod shell;
pub mod transactions;

pub use account_form::{AccountForm, AccountFormError};
pub use accounts::{AccountsPresenter, AccountsScreen};
pub use empty::EmptyState;
pub use onboarding::{FinishHandler, OnboardingFlow, OnboardingResult, OnboardingScreen};
pub use quick_add::{QuickAddForm, QuickAddScreen};
pub use shell::{AppShell, Nav};
pub use transactions::{TransactionsPresenter, TransactionsScreen};
