//! Test client: sends requests straight into the axum router (no network),
//! backed by the fresh per-test database that `#[sqlx::test]` provides.
#![allow(dead_code)]

use std::collections::HashMap;

use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
};
use backend::{AppState, app, config::Config};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub struct Api(Router);

#[derive(Clone)]
pub struct User {
    pub id: String,
    pub token: String,
    pub email: String,
}

pub struct Resp {
    pub status: StatusCode,
    pub body: Value,
}

impl Resp {
    #[track_caller]
    pub fn expect(self, status: StatusCode) -> Value {
        assert_eq!(
            self.status, status,
            "unexpected status, body: {}",
            self.body
        );
        self.body
    }

    #[track_caller]
    pub fn expect_error(self, status: StatusCode, code: &str) {
        assert_eq!(
            self.status, status,
            "unexpected status, body: {}",
            self.body
        );
        assert_eq!(self.body["error"]["code"], code, "body: {}", self.body);
    }
}

impl Api {
    pub fn new(db: PgPool) -> Self {
        Self::with_config(db, |_| {})
    }

    /// Like `new`, but lets a test tweak the config (e.g. turn on `restrict_access`).
    pub fn with_config(db: PgPool, tweak: impl FnOnce(&mut Config)) -> Self {
        let mut config = Config {
            jwt_secret: "test-secret-test-secret-test-secret".into(),
            google_client_ids: vec![],
            dev_auth: true,
            token_ttl_days: 1,
            restrict_access: false,
        };
        tweak(&mut config);
        Api(app(AppState::new(db, config)))
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        user: Option<&User>,
        body: Option<Value>,
    ) -> Resp {
        let mut req = Request::builder().method(method).uri(path);
        if let Some(u) = user {
            req = req.header("authorization", format!("Bearer {}", u.token));
        }
        let req = match body {
            Some(b) => req
                .header("content-type", "application/json")
                .body(Body::from(b.to_string())),
            None => req.body(Body::empty()),
        }
        .unwrap();
        let res = self.0.clone().oneshot(req).await.unwrap();
        let status = res.status();
        let bytes = res.into_body().collect().await.unwrap().to_bytes();
        Resp {
            status,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        }
    }

    pub async fn user(&self, name: &str) -> User {
        let email = format!("{name}-{}@example.test", uuid::Uuid::new_v4().simple());
        let b = self
            .call(
                Method::POST,
                "/v1/auth/dev",
                None,
                Some(json!({"email": email, "name": name})),
            )
            .await
            .expect(StatusCode::OK);
        User {
            id: b["user"]["id"].as_str().unwrap().into(),
            token: b["token"].as_str().unwrap().into(),
            email,
        }
    }

    /// Creates a group owned by `owner` (admin) containing `others`.
    pub async fn group(&self, owner: &User, others: &[&User]) -> String {
        let g = self
            .call(
                Method::POST,
                "/v1/groups",
                Some(owner),
                Some(json!({"name": "test"})),
            )
            .await
            .expect(StatusCode::CREATED);
        let id = g["id"].as_str().unwrap().to_string();
        for u in others {
            self.call(
                Method::POST,
                &format!("/v1/groups/{id}/members"),
                Some(owner),
                Some(json!({"email": u.email})),
            )
            .await
            .expect(StatusCode::OK);
        }
        id
    }

    pub async fn add_expense(&self, group: &str, as_user: &User, body: Value) -> Resp {
        self.call(
            Method::POST,
            &format!("/v1/groups/{group}/expenses"),
            Some(as_user),
            Some(body),
        )
        .await
    }

    /// Net balance per user id (missing = 0). Asserts the group nets to zero.
    pub async fn balances(&self, group: &str, as_user: &User) -> HashMap<String, i64> {
        let b = self
            .call(
                Method::GET,
                &format!("/v1/groups/{group}/balances"),
                Some(as_user),
                None,
            )
            .await
            .expect(StatusCode::OK);
        let map: HashMap<String, i64> = b
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["user_id"].as_str().unwrap().to_string(),
                    r["net_cents"].as_i64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            map.values().sum::<i64>(),
            0,
            "balances must net to zero: {b}"
        );
        map
    }

    pub async fn remove(&self, group: &str, as_user: &User, target: &User) -> Resp {
        self.call(
            Method::DELETE,
            &format!("/v1/groups/{group}/members/{}", target.id),
            Some(as_user),
            None,
        )
        .await
    }

    pub async fn set_role(&self, group: &str, as_user: &User, target: &User, role: &str) -> Resp {
        self.call(
            Method::PATCH,
            &format!("/v1/groups/{group}/members/{}", target.id),
            Some(as_user),
            Some(json!({"role": role})),
        )
        .await
    }
}

pub fn expense(payer: &User, amount: i64, desc: &str, splits: &[(&User, i64)]) -> Value {
    json!({
        "payer_id": payer.id, "amount_cents": amount, "description": desc,
        "splits": splits.iter().map(|(u, s)| json!({"debtor_id": u.id, "share_cents": s})).collect::<Vec<_>>()
    })
}

pub fn settlement(from: &User, to: &User, amount: i64) -> Value {
    json!({
        "kind": "settlement", "payer_id": from.id, "amount_cents": amount, "description": "settle up",
        "splits": [{"debtor_id": to.id, "share_cents": amount}]
    })
}

pub fn bal(map: &HashMap<String, i64>, u: &User) -> i64 {
    map.get(&u.id).copied().unwrap_or(0)
}
