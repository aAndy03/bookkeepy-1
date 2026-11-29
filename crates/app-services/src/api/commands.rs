// SPDX-License-Identifier: GPL-3.0-or-later
//! Write commands for the screens (M3-D). RULE-UI-004: the UI calls ONLY these — every
//! command goes through the ledger (which posts audit + outbox atomically) with
//! `Actor::User` and a reason. All commands are audited; undo never applies to them
//! (RULE-UNDO-001) — edits post linked reversals via `replace`.

use bookkeepy_bus::Bus;
use bookkeepy_contracts::Actor;
use bookkeepy_core::EntityId;
use bookkeepy_ledger::api::{accounts, catalog, transactions};
use bookkeepy_ledger::{NewTransaction, TxStatus};
use bookkeepy_storage::Db;

use super::app::AppError;

/// Create an account (M3-40). Currency validated against `data/currencies.toml`.
pub fn create_account(
    db: &Db,
    bus: &Bus,
    name: &str,
    ty: accounts::AccountType,
    currency: &str,
    reason: &str,
) -> Result<EntityId, AppError> {
    Ok(accounts::create(
        db,
        bus,
        &Actor::User,
        name,
        ty,
        currency,
        reason,
    )?)
}

/// Rename / archive / restore an account via the SHARED action engines (M3-38, F21) —
/// one engine, localized at the UI; the audit event is posted by the shared action.
pub fn rename_account(
    db: &Db,
    bus: &Bus,
    account: &accounts::Account,
    new_name: &str,
    reason: &str,
) -> Result<(), AppError> {
    Ok(accounts::rename_account(
        db,
        bus,
        &Actor::User,
        account,
        new_name,
        reason,
    )?)
}

/// Archive an account (soft delete — ADR-0024).
pub fn archive_account(
    db: &Db,
    bus: &Bus,
    account: &accounts::Account,
    reason: &str,
) -> Result<(), AppError> {
    accounts::archive_account(db, bus, &Actor::User, account, reason)?;
    Ok(())
}

/// Post a transaction (M3-42): compiles to balanced postings, validates, posts with
/// audit + outbox atomically.
pub fn post_transaction(
    db: &Db,
    bus: &Bus,
    new: NewTransaction,
    reason: &str,
) -> Result<EntityId, AppError> {
    Ok(transactions::create(db, bus, &Actor::User, new, reason)?)
}

/// Edit a transaction (M3-43): posts a linked reversal + replacement (audit chain).
pub fn edit_transaction(
    db: &Db,
    bus: &Bus,
    old_tx_id: EntityId,
    new: NewTransaction,
    reason: &str,
) -> Result<EntityId, AppError> {
    Ok(transactions::replace(
        db,
        bus,
        &Actor::User,
        old_tx_id,
        new,
        reason,
    )?)
}

/// Void a transaction (M3-44): status → voided with a linked reversal.
pub fn void_transaction(db: &Db, bus: &Bus, tx_id: EntityId, reason: &str) -> Result<(), AppError> {
    Ok(transactions::set_status(
        db,
        bus,
        &Actor::User,
        tx_id,
        TxStatus::Voided,
        reason,
    )?)
}

/// Status transition (M3-45) — validated by the lifecycle engine (`can_transition`).
pub fn set_tx_status(
    db: &Db,
    bus: &Bus,
    tx_id: EntityId,
    status: TxStatus,
    reason: &str,
) -> Result<(), AppError> {
    transactions::set_status(db, bus, &Actor::User, tx_id, status, reason)?;
    Ok(())
}

/// Quick-create catalog rows from pickers (M3-51).
pub fn create_category(
    db: &Db,
    bus: &Bus,
    name: &str,
    account_type: accounts::AccountType,
    reason: &str,
) -> Result<EntityId, AppError> {
    Ok(catalog::create_category(
        db,
        bus,
        &Actor::User,
        name,
        None,
        account_type,
        reason,
    )?)
}

/// Quick-create a tag.
pub fn create_tag(db: &Db, bus: &Bus, name: &str, reason: &str) -> Result<EntityId, AppError> {
    Ok(catalog::create_tag(db, bus, &Actor::User, name, reason)?)
}

/// Quick-create a payee (party).
pub fn create_party(db: &Db, bus: &Bus, name: &str, reason: &str) -> Result<EntityId, AppError> {
    Ok(catalog::create_party(db, bus, &Actor::User, name, reason)?)
}

/// Get-or-create a category by name (idempotent — quick-create from pickers, M3-51).
pub fn ensure_category(
    db: &Db,
    bus: &Bus,
    name: &str,
    account_type: accounts::AccountType,
    reason: &str,
) -> Result<EntityId, AppError> {
    if let Some((id, _)) = catalog::list_categories(db, true)?
        .into_iter()
        .map(|c| (c.id, c.name))
        .find(|(_, n)| n == name)
    {
        return Ok(id);
    }
    create_category(db, bus, name, account_type, reason)
}

/// Get-or-create a payee (party) by name (idempotent — M3-51).
pub fn ensure_party(db: &Db, bus: &Bus, name: &str, reason: &str) -> Result<EntityId, AppError> {
    if let Some((id, _, _)) = catalog::list_simple(db, "parties", true)?
        .into_iter()
        .find(|(_, n, _)| n == name)
    {
        return Ok(id);
    }
    create_party(db, bus, name, reason)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bookkeepy_storage::Db;

    fn temp_app() -> (tempfile::TempDir, Db, Bus) {
        let dir = tempfile::tempdir().expect("tempdir");
        let db = Db::open(&dir.path().join("app.db")).expect("open");
        (dir, db, Bus::new())
    }

    #[test]
    fn create_account_then_list_it_via_queries() {
        let (_d, db, bus) = temp_app();
        let id = create_account(
            &db,
            &bus,
            "Wallet",
            accounts::AccountType::Asset,
            "RON",
            "test",
        )
        .expect("create");
        let rows = crate::api::queries::accounts_with_balances(&db, None).expect("q");
        assert!(
            rows.iter()
                .any(|r| r.account.id == id && r.account.name == "Wallet")
        );
    }

    #[test]
    fn ensure_category_and_party_are_idempotent() {
        let (_d, db, bus) = temp_app();
        let a =
            ensure_category(&db, &bus, "Coffee", accounts::AccountType::Expense, "t").expect("c");
        let b =
            ensure_category(&db, &bus, "Coffee", accounts::AccountType::Expense, "t").expect("c");
        assert_eq!(a, b, "same name → same id");
        let p1 = ensure_party(&db, &bus, "Ana", "t").expect("p");
        let p2 = ensure_party(&db, &bus, "Ana", "t").expect("p");
        assert_eq!(p1, p2);
    }

    #[test]
    fn post_expense_then_page_it() {
        let (_d, db, bus) = temp_app();
        let wallet = create_account(
            &db,
            &bus,
            "Wallet",
            accounts::AccountType::Asset,
            "RON",
            "t",
        )
        .expect("account");
        let cat = create_category(&db, &bus, "Groceries", accounts::AccountType::Expense, "t")
            .expect("category");
        let new = NewTransaction {
            kind: bookkeepy_ledger::TxKind::Expense,
            amount: bookkeepy_core::Money::new(
                14250,
                bookkeepy_core::CurrencyCode::new("RON").expect("RON"),
            ),
            from: Some(wallet),
            to: None,
            category_id: Some(cat),
            payee_id: None,
            tag_ids: vec![],
            note: None,
            value_ts: jiff::Timestamp::now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        };
        let tx = post_transaction(&db, &bus, new, "test").expect("post");
        let page =
            crate::api::queries::transactions_page(&db, &Default::default(), 50, 0).expect("page");
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].tx.id, tx);
        assert!(page[0].amount.is_some());
        assert_eq!(page[0].category.as_deref(), Some("Groceries"));
        // void it (M3-44) — audited
        void_transaction(&db, &bus, tx, "test void").expect("void");
        let page = crate::api::queries::transactions_page(
            &db,
            &crate::api::queries::TxFilter {
                statuses: vec![TxStatus::Voided],
                ..Default::default()
            },
            50,
            0,
        )
        .expect("page");
        assert_eq!(page.len(), 1);
    }
}
