// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg(test)]
//! Tests for the transactions api (split per RULE-MOD-002 / the 800-line guard, M3-14).

use super::*;
use crate::api::accounts::{AccountType, create as create_account};
use crate::api::balances;
use bookkeepy_core::CurrencyCode;

fn setup() -> (tempfile::TempDir, Db, Bus, EntityId, EntityId, EntityId) {
    let tmp = tempfile::tempdir().unwrap();
    let db = Db::open(&tmp.path().join("app.db")).unwrap();
    let bus = Bus::new();
    let cash = create_account(
        &db,
        &bus,
        &Actor::User,
        "Cash",
        AccountType::Asset,
        "RON",
        "s",
    )
    .unwrap();
    let bank = create_account(
        &db,
        &bus,
        &Actor::User,
        "Bank",
        AccountType::Asset,
        "RON",
        "s",
    )
    .unwrap();
    let food = catalog::create_category(
        &db,
        &bus,
        &Actor::User,
        "Food",
        None,
        AccountType::Expense,
        "s",
    )
    .unwrap();
    (tmp, db, bus, cash, bank, food)
}

#[test]
fn expense_posts_balanced_and_moves_balance() {
    let (_t, db, bus, cash, _bank, food) = setup();
    let ron = CurrencyCode::new("RON").unwrap();
    let tx = create(
        &db,
        &bus,
        &Actor::User,
        NewTransaction {
            kind: TxKind::Expense,
            amount: Money::new(2500, ron),
            from: Some(cash),
            to: None,
            category_id: Some(food),
            payee_id: None,
            tag_ids: vec![],
            note: Some("groceries".into()),
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        },
        "buy food",
    )
    .unwrap();
    let row = get(&db, tx).unwrap().unwrap();
    assert_eq!(row.status, TxStatus::Cleared);
    let bal = balances::account_balance(&db, cash, None).unwrap();
    assert_eq!(bal.amount_minor(), -2500); // credit-normal? asset is debit-normal; credit reduces
    entries::verify_chains(&db).unwrap();
    // void it -> reversal nets it out
    set_status(&db, &bus, &Actor::User, tx, TxStatus::Voided, "mistake").unwrap();
    let bal = balances::account_balance(&db, cash, None).unwrap();
    assert_eq!(bal.amount_minor(), 0);
    assert!(crate::api::lifecycle::entry_is_reversed(&db, row.entry_id.unwrap()).unwrap());
}

#[test]
fn transfer_and_replace_chain() {
    let (_t, db, bus, cash, bank, _food) = setup();
    let ron = CurrencyCode::new("RON").unwrap();
    let tx = create(
        &db,
        &bus,
        &Actor::User,
        NewTransaction {
            kind: TxKind::Transfer,
            amount: Money::new(10000, ron.clone()),
            from: Some(cash),
            to: Some(bank),
            category_id: None,
            payee_id: None,
            tag_ids: vec![],
            note: None,
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        },
        "move",
    )
    .unwrap();
    assert_eq!(
        balances::account_balance(&db, bank, None)
            .unwrap()
            .amount_minor(),
        10000
    );
    assert_eq!(
        balances::account_balance(&db, cash, None)
            .unwrap()
            .amount_minor(),
        -10000
    );
    // edit: replace with a different amount
    let tx2 = replace(
        &db,
        &bus,
        &Actor::User,
        tx,
        NewTransaction {
            kind: TxKind::Transfer,
            amount: Money::new(7000, ron),
            from: Some(cash),
            to: Some(bank),
            category_id: None,
            payee_id: None,
            tag_ids: vec![],
            note: None,
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        },
        "fix amount",
    )
    .unwrap();
    let old = get(&db, tx).unwrap().unwrap();
    assert_eq!(old.status, TxStatus::Voided);
    let new = get(&db, tx2).unwrap().unwrap();
    assert_eq!(new.replaces, Some(tx));
    assert_eq!(
        balances::account_balance(&db, bank, None)
            .unwrap()
            .amount_minor(),
        7000
    );
    entries::verify_chains(&db).unwrap();
}

#[test]
fn self_transfer_rejected() {
    let (_t, db, bus, cash, _bank, _food) = setup();
    let ron = CurrencyCode::new("RON").unwrap();
    let err = create(
        &db,
        &bus,
        &Actor::User,
        NewTransaction {
            kind: TxKind::Transfer,
            amount: Money::new(100, ron),
            from: Some(cash),
            to: Some(cash), // same account — BK-LEDGER-0009
            category_id: None,
            payee_id: None,
            tag_ids: vec![],
            note: None,
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        },
        "self",
    )
    .unwrap_err();
    assert_eq!(err.code(), "BK-LEDGER-0009");
}

#[test]
fn duplicate_schedule_occurrence_rejected_in_tx() {
    let (_t, db, bus, cash, _bank, food) = setup();
    let ron = CurrencyCode::new("RON").unwrap();
    let sid = EntityId::new();
    let occ: jiff::civil::Date = "2026-03-31".parse().unwrap();
    let mk = || NewTransaction {
        kind: TxKind::Expense,
        amount: Money::new(100, ron.clone()),
        from: Some(cash),
        to: None,
        category_id: Some(food),
        payee_id: None,
        tag_ids: vec![],
        note: None,
        value_ts: now(),
        status: TxStatus::Cleared,
        schedule_id: Some(sid),
        occurrence_date: Some(occ),
    };
    create(&db, &bus, &Actor::User, mk(), "first").unwrap();
    // second materialization of the SAME occurrence must fail BK-RECUR-0003
    // (in-tx guard; the v4 partial unique index is the DB backstop)
    let err = create(&db, &bus, &Actor::User, mk(), "dupe").unwrap_err();
    assert_eq!(err.code(), "BK-RECUR-0003");
}

#[test]
fn replace_inherits_schedule_link() {
    let (_t, db, bus, cash, _bank, food) = setup();
    let ron = CurrencyCode::new("RON").unwrap();
    let sid = EntityId::new();
    let occ: jiff::civil::Date = "2026-03-31".parse().unwrap();
    let tx = create(
        &db,
        &bus,
        &Actor::User,
        NewTransaction {
            kind: TxKind::Expense,
            amount: Money::new(100, ron.clone()),
            from: Some(cash),
            to: None,
            category_id: Some(food),
            payee_id: None,
            tag_ids: vec![],
            note: Some("orig".into()),
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: Some(sid),
            occurrence_date: Some(occ),
        },
        "materialized",
    )
    .unwrap();
    // edit WITHOUT re-passing the schedule fields — the replacement must inherit them
    let tx2 = replace(
        &db,
        &bus,
        &Actor::User,
        tx,
        NewTransaction {
            kind: TxKind::Expense,
            amount: Money::new(200, ron),
            from: Some(cash),
            to: None,
            category_id: Some(food),
            payee_id: None,
            tag_ids: vec![],
            note: Some("edited".into()),
            value_ts: now(),
            status: TxStatus::Cleared,
            schedule_id: None,
            occurrence_date: None,
        },
        "edit",
    )
    .unwrap();
    let new = get(&db, tx2).unwrap().unwrap();
    assert_eq!(new.schedule_id, Some(sid));
    assert_eq!(new.occurrence_date, Some(occ));
    assert_eq!(get(&db, tx).unwrap().unwrap().status, TxStatus::Voided);
    entries::verify_chains(&db).unwrap();
    crate::api::balances::assert_trial_balance(&db, None).unwrap();
}
