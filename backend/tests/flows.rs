//! End-to-end user flows through the API router, each against a fresh database.
//! Run with `cargo test` (needs the docker db: `docker compose up -d db`).

mod common;

use axum::http::{Method, StatusCode};
use common::*;
use serde_json::json;
use sqlx::PgPool;

/// Every validation rule rejects with the expected error code, and records nothing.
#[sqlx::test]
async fn rejects_invalid_expenses(db: PgPool) {
    let api = Api::new(db);
    let (a, b, outsider) = (
        api.user("alice").await,
        api.user("bob").await,
        api.user("outsider").await,
    );
    let g = api.group(&a, &[&b]).await;
    let cases = [
        (
            expense(&a, 1000, "x", &[(&a, 400), (&b, 500)]),
            "splits_do_not_sum",
        ),
        (expense(&a, 1000, "x", &[(&outsider, 1000)]), "non_member"),
        (expense(&outsider, 1000, "x", &[(&a, 1000)]), "non_member"),
        (expense(&a, 0, "x", &[(&a, 0)]), "invalid_amount"),
        (
            expense(&a, 1000, "x", &[(&a, 1100), (&b, -100)]),
            "invalid_share",
        ),
        (
            expense(&a, 1000, "x", &[(&a, 500), (&a, 500)]),
            "duplicate_debtor",
        ),
        (
            expense(&a, 1000, "  ", &[(&a, 1000)]),
            "invalid_description",
        ),
        (expense(&a, 1000, "x", &[]), "no_splits"),
        (
            {
                let mut e = expense(&a, 1000, "x", &[(&a, 1000)]);
                e["currency"] = json!("usd");
                e
            },
            "invalid_currency",
        ),
        (settlement(&a, &a, 1000), "invalid_settlement"),
        (
            {
                let mut e = settlement(&a, &b, 1000);
                e["splits"] = json!([
            {"debtor_id": b.id, "share_cents": 500}, {"debtor_id": a.id, "share_cents": 500}]);
                e
            },
            "invalid_settlement",
        ),
    ];
    for (body, code) in cases {
        api.add_expense(&g, &a, body)
            .await
            .expect_error(StatusCode::UNPROCESSABLE_ENTITY, code);
    }
    let feed = api
        .call(
            Method::GET,
            &format!("/v1/groups/{g}/expenses"),
            Some(&a),
            None,
        )
        .await
        .expect(StatusCode::OK);
    assert!(feed["items"].as_array().unwrap().is_empty());
}

#[sqlx::test]
async fn health_and_auth(db: PgPool) {
    let api = Api::new(db);
    api.call(Method::GET, "/health", None, None)
        .await
        .expect(StatusCode::OK);
    api.call(Method::GET, "/v1/groups", None, None)
        .await
        .expect_error(StatusCode::UNAUTHORIZED, "unauthorized");
    let u = api.user("solo").await;
    api.call(
        Method::GET,
        "/v1/me",
        Some(&User {
            token: "garbage".into(),
            ..u.clone()
        }),
        None,
    )
    .await
    .expect_error(StatusCode::UNAUTHORIZED, "unauthorized");
    let me = api
        .call(Method::GET, "/v1/me", Some(&u), None)
        .await
        .expect(StatusCode::OK);
    assert_eq!(me["id"], u.id.as_str());
}

/// The full lifecycle of a group: expenses, a failed then corrected entry,
/// settling up, members leaving, and members blocked from leaving with debts.
#[sqlx::test]
async fn group_lifecycle(db: PgPool) {
    let api = Api::new(db);
    let (alice, bob, carol) = (
        api.user("alice").await,
        api.user("bob").await,
        api.user("carol").await,
    );
    let g = api.group(&alice, &[&bob, &carol]).await;

    // 1. An expense whose splits don't add up is rejected, and nothing is recorded.
    api.add_expense(
        &g,
        &alice,
        expense(
            &alice,
            9000,
            "Cabin",
            &[(&alice, 3000), (&bob, 3000), (&carol, 2000)],
        ),
    )
    .await
    .expect_error(StatusCode::UNPROCESSABLE_ENTITY, "splits_do_not_sum");
    assert!(api.balances(&g, &alice).await.is_empty());

    // 2. Corrected, it goes through.
    api.add_expense(
        &g,
        &alice,
        expense(
            &alice,
            9000,
            "Cabin",
            &[(&alice, 3000), (&bob, 3000), (&carol, 3000)],
        ),
    )
    .await
    .expect(StatusCode::CREATED);

    // 3. More transactions, from different payers and with uneven splits.
    api.add_expense(
        &g,
        &bob,
        expense(
            &bob,
            6000,
            "Groceries",
            &[(&alice, 2000), (&bob, 2000), (&carol, 2000)],
        ),
    )
    .await
    .expect(StatusCode::CREATED);
    api.add_expense(
        &g,
        &carol,
        expense(&carol, 1500, "Taxi", &[(&carol, 750), (&alice, 750)]),
    )
    .await
    .expect(StatusCode::CREATED);

    let b = api.balances(&g, &bob).await;
    assert_eq!(
        (bal(&b, &alice), bal(&b, &bob), bal(&b, &carol)),
        (3250, 1000, -4250)
    );

    // 4. Bob is owed money, so he can't leave or be removed yet.
    api.remove(&g, &bob, &bob)
        .await
        .expect_error(StatusCode::CONFLICT, "outstanding_balance");
    api.remove(&g, &alice, &bob)
        .await
        .expect_error(StatusCode::CONFLICT, "outstanding_balance");

    // 5. Carol settles up with both of them.
    api.add_expense(&g, &carol, settlement(&carol, &alice, 3250))
        .await
        .expect(StatusCode::CREATED);
    api.add_expense(&g, &carol, settlement(&carol, &bob, 1000))
        .await
        .expect(StatusCode::CREATED);
    assert!(
        api.balances(&g, &alice).await.is_empty(),
        "everyone should be settled"
    );

    // 6. Now the admin can remove Bob, and he loses access to the group.
    api.remove(&g, &alice, &bob)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.call(Method::GET, &format!("/v1/groups/{g}"), Some(&bob), None)
        .await
        .expect_error(StatusCode::NOT_FOUND, "not_found");
    let detail = api
        .call(Method::GET, &format!("/v1/groups/{g}"), Some(&alice), None)
        .await
        .expect(StatusCode::OK);
    assert_eq!(detail["members"].as_array().unwrap().len(), 2);

    // History is kept: Bob still appears in older expenses.
    let feed = api
        .call(
            Method::GET,
            &format!("/v1/groups/{g}/expenses"),
            Some(&alice),
            None,
        )
        .await
        .expect(StatusCode::OK);
    assert_eq!(feed["items"].as_array().unwrap().len(), 5);

    // 7. Former members can't be added to new expenses.
    api.add_expense(
        &g,
        &alice,
        expense(&alice, 1000, "Dinner", &[(&alice, 500), (&bob, 500)]),
    )
    .await
    .expect_error(StatusCode::UNPROCESSABLE_ENTITY, "non_member");

    // 8. More transactions; now Carol owes Alice.
    api.add_expense(
        &g,
        &alice,
        expense(&alice, 2000, "Dinner", &[(&alice, 1000), (&carol, 1000)]),
    )
    .await
    .expect(StatusCode::CREATED);
    let b = api.balances(&g, &alice).await;
    assert_eq!((bal(&b, &alice), bal(&b, &carol)), (1000, -1000));

    // 9. Neither the debtor nor the creditor can leave or be removed while unsettled.
    api.remove(&g, &alice, &carol)
        .await
        .expect_error(StatusCode::CONFLICT, "outstanding_balance");
    api.remove(&g, &carol, &carol)
        .await
        .expect_error(StatusCode::CONFLICT, "outstanding_balance");
    // Carol isn't an admin, so she can't remove Alice regardless.
    api.remove(&g, &carol, &alice)
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");

    // 10. Settle, then Carol may leave. Alice is alone and may leave too, emptying the group.
    api.add_expense(&g, &carol, settlement(&carol, &alice, 1000))
        .await
        .expect(StatusCode::CREATED);
    api.remove(&g, &carol, &carol)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.remove(&g, &alice, &alice)
        .await
        .expect(StatusCode::NO_CONTENT);
    let groups = api
        .call(Method::GET, "/v1/groups", Some(&alice), None)
        .await
        .expect(StatusCode::OK);
    assert!(
        !groups
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == g.as_str())
    );
}

/// Editing a mistaken expense changes the balances, and only the right people can edit.
#[sqlx::test]
async fn edit_and_permissions_flow(db: PgPool) {
    let api = Api::new(db);
    let (alice, bob, carol) = (
        api.user("alice").await,
        api.user("bob").await,
        api.user("carol").await,
    );
    let g = api.group(&alice, &[&bob, &carol]).await;

    let e = api
        .add_expense(
            &g,
            &bob,
            expense(&bob, 3000, "Tickets", &[(&alice, 1500), (&bob, 1500)]),
        )
        .await
        .expect(StatusCode::CREATED);
    let path = format!("/v1/expenses/{}", e["id"].as_str().unwrap());

    // Carol (a member, not the creator) can't edit or delete Bob's expense.
    let fix = expense(
        &bob,
        3000,
        "Tickets",
        &[(&alice, 1000), (&bob, 1000), (&carol, 1000)],
    );
    api.call(Method::PUT, &path, Some(&carol), Some(fix.clone()))
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");
    api.call(Method::DELETE, &path, Some(&carol), None)
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");

    // An invalid edit is rejected and the original stands.
    let bad = expense(&bob, 3000, "Tickets", &[(&alice, 1000), (&bob, 1000)]);
    api.call(Method::PUT, &path, Some(&bob), Some(bad))
        .await
        .expect_error(StatusCode::UNPROCESSABLE_ENTITY, "splits_do_not_sum");
    let b = api.balances(&g, &alice).await;
    assert_eq!(
        (bal(&b, &alice), bal(&b, &bob), bal(&b, &carol)),
        (-1500, 1500, 0)
    );

    // The creator fixes it to include Carol.
    api.call(Method::PUT, &path, Some(&bob), Some(fix))
        .await
        .expect(StatusCode::OK);
    let b = api.balances(&g, &alice).await;
    assert_eq!(
        (bal(&b, &alice), bal(&b, &bob), bal(&b, &carol)),
        (-1000, 2000, -1000)
    );

    // The admin can delete anyone's expense, which clears the balances.
    api.call(Method::DELETE, &path, Some(&alice), None)
        .await
        .expect(StatusCode::NO_CONTENT);
    assert!(api.balances(&g, &alice).await.is_empty());

    // Admin handover: promote Carol, after which Alice can step down, but Carol can't (last admin).
    let members = format!("/v1/groups/{g}/members");
    api.call(
        Method::PATCH,
        &format!("{members}/{}", carol.id),
        Some(&bob),
        Some(json!({"role": "admin"})),
    )
    .await
    .expect_error(StatusCode::FORBIDDEN, "forbidden");
    api.call(
        Method::PATCH,
        &format!("{members}/{}", carol.id),
        Some(&alice),
        Some(json!({"role": "admin"})),
    )
    .await
    .expect(StatusCode::OK);
    api.call(
        Method::PATCH,
        &format!("{members}/{}", alice.id),
        Some(&alice),
        Some(json!({"role": "member"})),
    )
    .await
    .expect(StatusCode::OK);
    api.call(
        Method::PATCH,
        &format!("{members}/{}", carol.id),
        Some(&carol),
        Some(json!({"role": "member"})),
    )
    .await
    .expect_error(StatusCode::CONFLICT, "last_admin");
    // Carol, now admin, can remove Alice (settled), but Alice can no longer remove Bob.
    api.remove(&g, &alice, &bob)
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");
    api.remove(&g, &carol, &alice)
        .await
        .expect(StatusCode::NO_CONTENT);
}

/// Outsiders can't see or write to a group.
#[sqlx::test]
async fn outsiders_are_isolated(db: PgPool) {
    let api = Api::new(db);
    let (alice, mallory) = (api.user("alice").await, api.user("mallory").await);
    let g = api.group(&alice, &[]).await;
    let e = api
        .add_expense(&g, &alice, expense(&alice, 100, "x", &[(&alice, 100)]))
        .await
        .expect(StatusCode::CREATED);

    for path in [
        format!("/v1/groups/{g}"),
        format!("/v1/groups/{g}/expenses"),
        format!("/v1/groups/{g}/balances"),
        format!("/v1/expenses/{}", e["id"].as_str().unwrap()),
    ] {
        api.call(Method::GET, &path, Some(&mallory), None)
            .await
            .expect_error(StatusCode::NOT_FOUND, "not_found");
    }
    api.add_expense(
        &g,
        &mallory,
        expense(&mallory, 100, "x", &[(&mallory, 100)]),
    )
    .await
    .expect_error(StatusCode::NOT_FOUND, "not_found");
    api.call(
        Method::POST,
        &format!("/v1/groups/{g}/members"),
        Some(&mallory),
        Some(json!({"email": mallory.email})),
    )
    .await
    .expect_error(StatusCode::NOT_FOUND, "not_found");
}

/// Paging through a long feed returns every expense exactly once, newest first.
#[sqlx::test]
async fn feed_pagination(db: PgPool) {
    let api = Api::new(db);
    let alice = api.user("alice").await;
    let g = api.group(&alice, &[]).await;
    for i in 0..25 {
        let mut body = expense(&alice, 100 + i, &format!("e{i:02}"), &[(&alice, 100 + i)]);
        body["occurred_at"] = json!(format!("2026-03-{:02}T12:00:00Z", i + 1));
        api.add_expense(&g, &alice, body)
            .await
            .expect(StatusCode::CREATED);
    }
    let mut seen = vec![];
    let mut cursor: Option<String> = None;
    loop {
        let q = cursor
            .as_ref()
            .map(|c| format!("&cursor={c}"))
            .unwrap_or_default();
        let page = api
            .call(
                Method::GET,
                &format!("/v1/groups/{g}/expenses?limit=10{q}"),
                Some(&alice),
                None,
            )
            .await
            .expect(StatusCode::OK);
        seen.extend(
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["description"].as_str().unwrap().to_string()),
        );
        match page["next_cursor"].as_str() {
            Some(c) => cursor = Some(c.into()),
            None => break,
        }
    }
    let expected: Vec<String> = (0..25).rev().map(|i| format!("e{i:02}")).collect();
    assert_eq!(seen, expected);
}

/// With RESTRICT_ACCESS on, only accounts in `allowed_emails` can sign in or
/// use the API, and removing an entry revokes existing sessions immediately.
#[sqlx::test]
async fn access_list(db: PgPool) {
    let api = Api::with_config(db.clone(), |c| c.restrict_access = true);
    let allow = |email: &'static str| {
        let db = db.clone();
        async move {
            sqlx::query("INSERT INTO allowed_emails (email) VALUES ($1)")
                .bind(email)
                .execute(&db)
                .await
                .unwrap();
        }
    };
    let login = |email: &str| {
        api.call(
            Method::POST,
            "/v1/auth/dev",
            None,
            Some(json!({"email": email, "name": "x"})),
        )
    };

    // Empty list fails closed.
    login("alice@gmail.com")
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");

    // Listed email gets in (case-insensitively); others don't, and no user row is created for them.
    allow("alice@gmail.com").await;
    let alice = login("Alice@Gmail.com").await.expect(StatusCode::OK);
    let token = alice["token"].as_str().unwrap().to_string();
    login("mallory@gmail.com")
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM users WHERE email = 'mallory@gmail.com'")
        .fetch_one(&db)
        .await
        .unwrap();
    assert_eq!(n, 0);

    // Whole-domain entries.
    allow("@example.com").await;
    login("bob@example.com").await.expect(StatusCode::OK);
    login("bob@notexample.com")
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");

    // Alice's session works until she's removed, then fails on the very next request.
    let alice_user = User {
        id: alice["user"]["id"].as_str().unwrap().into(),
        token,
        email: "alice@gmail.com".into(),
    };
    api.call(Method::GET, "/v1/me", Some(&alice_user), None)
        .await
        .expect(StatusCode::OK);
    sqlx::query("DELETE FROM allowed_emails WHERE email = 'alice@gmail.com'")
        .execute(&db)
        .await
        .unwrap();
    api.call(Method::GET, "/v1/me", Some(&alice_user), None)
        .await
        .expect_error(StatusCode::FORBIDDEN, "forbidden");

    // Without RESTRICT_ACCESS, the list is ignored.
    let open = Api::new(db.clone());
    open.user("anyone").await;
}

/// Deleting groups (admins only) and accounts (only once out of every group).
#[sqlx::test]
async fn deletion_flow(db: PgPool) {
    let api = Api::new(db);
    let (alice, bob, carol, dave) = (
        api.user("alice").await,
        api.user("bob").await,
        api.user("carol").await,
        api.user("dave").await,
    );
    let g = api.group(&alice, &[&bob]).await;
    api.add_expense(
        &g,
        &alice,
        expense(&alice, 1000, "Lunch", &[(&alice, 500), (&bob, 500)]),
    )
    .await
    .expect(StatusCode::CREATED);

    // Only admins can delete a group.
    let path = format!("/v1/groups/{g}");
    api.call(Method::DELETE, &path, Some(&bob), None)
        .await
        .expect(StatusCode::FORBIDDEN);
    // Members can't delete their account while they're in a group.
    api.call(Method::DELETE, "/v1/me", Some(&bob), None)
        .await
        .expect_error(StatusCode::CONFLICT, "in_groups");

    // An admin deletes the group, with its expenses and memberships.
    api.call(Method::DELETE, &path, Some(&alice), None)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.call(Method::GET, &path, Some(&alice), None)
        .await
        .expect(StatusCode::NOT_FOUND);
    let groups = api
        .call(Method::GET, "/v1/groups", Some(&bob), None)
        .await
        .expect(StatusCode::OK);
    assert_eq!(groups, json!([]));

    // Now bob can delete his account; his token stops working.
    api.call(Method::DELETE, "/v1/me", Some(&bob), None)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.call(Method::GET, "/v1/me", Some(&bob), None)
        .await
        .expect(StatusCode::UNAUTHORIZED);

    // Someone with history in a group they left is anonymized, not removed.
    let g2 = api.group(&carol, &[&dave]).await;
    api.add_expense(
        &g2,
        &dave,
        expense(&dave, 600, "Taxi", &[(&carol, 300), (&dave, 300)]),
    )
    .await
    .expect(StatusCode::CREATED);
    api.add_expense(&g2, &carol, settlement(&carol, &dave, 300))
        .await
        .expect(StatusCode::CREATED);
    api.remove(&g2, &dave, &dave)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.call(Method::DELETE, "/v1/me", Some(&dave), None)
        .await
        .expect(StatusCode::NO_CONTENT);
    api.call(Method::GET, "/v1/me", Some(&dave), None)
        .await
        .expect(StatusCode::UNAUTHORIZED);
    let feed = api
        .call(
            Method::GET,
            &format!("/v1/groups/{g2}/expenses"),
            Some(&carol),
            None,
        )
        .await
        .expect(StatusCode::OK);
    assert_eq!(
        feed["items"].as_array().unwrap().len(),
        2,
        "history is kept"
    );
}
