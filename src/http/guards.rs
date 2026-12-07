use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::User;

/// Authenticates API requests by the `Authorization: Bearer` token from "Mi cuenta".
#[singleton]
pub struct ApiTokens;

impl ApiTokens {
    /// Only this hash is stored, so a leaked database doesn't leak working tokens.
    pub fn hash(token: &str) -> String {
        hex::encode(Sha256::digest(token))
    }
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        User::first_where(User::api_token.eq(Self::hash(token))).await
    }
}
