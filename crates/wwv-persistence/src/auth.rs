use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use sqlx::{FromRow, PgPool};
use subtle::ConstantTimeEq;
use unicode_normalization::UnicodeNormalization;
use wwv_core::Edition;

pub fn generate_better_auth_id() -> String {
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut rng = rand::rng();
    (0..32)
        .map(|_| {
            let index = rand::Rng::random_range(&mut rng, 0..CHARSET.len());
            CHARSET[index] as char
        })
        .collect()
}

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error(
        "API_KEY_HMAC_SECRET must be set and distinct from BETTER_AUTH_SECRET in {edition} edition"
    )]
    MissingDistinctSigningKey { edition: &'static str },
    #[error("API_KEY_HMAC_SECRET (or BETTER_AUTH_SECRET) must be set")]
    MissingSigningKey,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
}

#[derive(Clone, PartialEq, Eq)]
pub struct GeneratedKey {
    pub prefix: String,
    pub secret: String,
    pub hashed_secret: String,
    pub full_token: String,
}

impl std::fmt::Debug for GeneratedKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GeneratedKey")
            .field("prefix", &self.prefix)
            .field("secret", &"[redacted]")
            .field("hashed_secret", &"[redacted]")
            .field("full_token", &"[redacted]")
            .finish()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthenticatedKey {
    pub user_id: String,
    pub key_id: String,
}

#[derive(Clone)]
pub struct ApiKeySigner {
    signing_key: String,
}

impl ApiKeySigner {
    pub fn from_env(edition: Edition) -> Result<Self, AuthError> {
        let dedicated = std::env::var("API_KEY_HMAC_SECRET").ok();
        let fallback = std::env::var("BETTER_AUTH_SECRET").ok();
        match edition {
            Edition::Cloud | Edition::Demo => {
                let Some(key) = dedicated.filter(|value| !value.is_empty()) else {
                    return Err(AuthError::MissingDistinctSigningKey {
                        edition: edition.as_str(),
                    });
                };
                if fallback.as_deref() == Some(key.as_str()) {
                    return Err(AuthError::MissingDistinctSigningKey {
                        edition: edition.as_str(),
                    });
                }
                Ok(Self { signing_key: key })
            }
            Edition::Local => {
                let key = dedicated
                    .or(fallback)
                    .filter(|value| !value.is_empty())
                    .ok_or(AuthError::MissingSigningKey)?;
                Ok(Self { signing_key: key })
            }
        }
    }

    pub fn hmac_hex(&self, secret: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(self.signing_key.as_bytes())
            .expect("HMAC accepts keys of any size");
        mac.update(secret.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn generate_api_key(&self) -> GeneratedKey {
        let mut prefix_bytes = [0u8; 6];
        rand::rng().fill_bytes(&mut prefix_bytes);
        let mut secret_bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut secret_bytes);
        let prefix = format!("wwv_{}", URL_SAFE_NO_PAD.encode(prefix_bytes));
        let secret = URL_SAFE_NO_PAD.encode(secret_bytes);
        let hashed_secret = self.hmac_hex(&secret);
        GeneratedKey {
            full_token: format!("{prefix}.{secret}"),
            prefix,
            secret,
            hashed_secret,
        }
    }

    /// Direct translation of upstream `authenticateApiKey` token parsing and
    /// constant-work comparison. It returns `None` for malformed tokens,
    /// lookup misses, database failures, and invalid secrets.
    pub async fn authenticate_api_key(
        &self,
        pool: &PgPool,
        authorization: Option<&str>,
    ) -> Option<AuthenticatedKey> {
        let header = authorization?.strip_prefix("Bearer ")?.trim();
        let (prefix, secret) = header.split_once('.')?;
        let row = sqlx::query_as::<_, UserApiKeySecretRow>(
            r#"SELECT id, "userId", "hashedSecret" FROM user_api_keys WHERE prefix = $1"#,
        )
        .bind(prefix)
        .fetch_optional(pool)
        .await
        .ok()?;
        let supplied = hex::decode(self.hmac_hex(secret)).ok()?;
        let stored_hex = row
            .as_ref()
            .map(|row| row.hashed_secret.clone())
            .unwrap_or_else(|| self.hmac_hex("__wwv_dummy__"));
        let stored = hex::decode(stored_hex).ok()?;
        let valid = supplied.ct_eq(&stored).unwrap_u8() == 1;
        let row = row?;
        if !valid {
            return None;
        }
        // Upstream intentionally does not block the request on lastUsedAt.
        let pool = pool.clone();
        let id = row.id.clone();
        tokio::spawn(async move {
            let _ = sqlx::query(r#"UPDATE user_api_keys SET "lastUsedAt" = now() WHERE id = $1"#)
                .bind(id)
                .execute(&pool)
                .await;
        });
        Some(AuthenticatedKey {
            user_id: row.user_id,
            key_id: row.id,
        })
    }
}

#[derive(FromRow)]
struct UserApiKeySecretRow {
    id: String,
    #[sqlx(rename = "userId")]
    user_id: String,
    #[sqlx(rename = "hashedSecret")]
    hashed_secret: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "emailVerified")]
    #[serde(rename = "emailVerified")]
    pub email_verified: bool,
    pub image: Option<String>,
    pub role: String,
    #[sqlx(rename = "createdAt")]
    #[serde(rename = "createdAt", with = "crate::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt", with = "crate::serde_millis::datetime")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Serialize, Deserialize, FromRow)]
pub struct Session {
    pub id: String,
    #[sqlx(rename = "userId")]
    #[serde(rename = "userId")]
    pub user_id: String,
    pub token: String,
    #[sqlx(rename = "expiresAt")]
    #[serde(rename = "expiresAt", with = "crate::serde_millis::datetime")]
    pub expires_at: DateTime<Utc>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .field("token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .finish()
    }
}

pub async fn count_users(pool: &PgPool) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(r#"SELECT count(*) FROM "user""#)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

pub async fn delete_user_sessions(pool: &PgPool, user_id: &str) -> Result<(), sqlx::Error> {
    sqlx::query(r#"DELETE FROM session WHERE "userId"=$1"#)
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_session_by_token(pool: &PgPool, token: &str) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM session WHERE token=$1")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn create_session(
    pool: &PgPool,
    user_id: &str,
    token: &str,
    expires_at: DateTime<Utc>,
) -> Result<Session, sqlx::Error> {
    create_session_with_metadata(pool, user_id, token, expires_at, None, None).await
}

pub async fn create_session_with_metadata(
    pool: &PgPool,
    user_id: &str,
    token: &str,
    expires_at: DateTime<Utc>,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
) -> Result<Session, sqlx::Error> {
    let id = generate_better_auth_id();
    sqlx::query_as::<_, Session>(
        r#"INSERT INTO session (id, "userId", token, "expiresAt", "ipAddress", "userAgent") VALUES ($1,$2,$3,$4,$5,$6)
        RETURNING id, "userId", token, "expiresAt""#,
    )
    .bind(&id)
    .bind(user_id)
    .bind(token)
    .bind(expires_at)
    .bind(ip_address)
    .bind(user_agent)
    .fetch_one(pool)
    .await
}

pub async fn get_session_user(pool: &PgPool, token: &str) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as::<_, User>(
        r#"SELECT u.id,u.name,u.email,u."emailVerified",u.image,u.role,u."createdAt",u."updatedAt"
        FROM session s JOIN "user" u ON u.id = s."userId"
        WHERE s.token = $1 AND s."expiresAt" > now()"#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await
}

pub async fn insert_user_api_key(
    pool: &PgPool,
    user_id: &str,
    tenant_id: Option<&str>,
    name: &str,
    key: &GeneratedKey,
) -> Result<String, sqlx::Error> {
    let id = generate_better_auth_id();
    sqlx::query(
        r#"INSERT INTO user_api_keys (id,"userId","tenantId",prefix,"hashedSecret",name) VALUES ($1,$2,$3,$4,$5,$6)"#,
    )
    .bind(&id)
    .bind(user_id)
    .bind(tenant_id)
    .bind(&key.prefix)
    .bind(&key.hashed_secret)
    .bind(name)
    .execute(pool)
    .await?;
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_key_matches_upstream_shape() {
        let signer = ApiKeySigner {
            signing_key: "test-signing-key".into(),
        };
        let key = signer.generate_api_key();
        assert!(key.prefix.starts_with("wwv_"));
        assert_eq!(key.prefix.len(), 12);
        assert_eq!(key.secret.len(), 43);
        assert_eq!(key.full_token, format!("{}.{}", key.prefix, key.secret));
        assert_eq!(key.hashed_secret.len(), 64);
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    #[error("password is too weak")]
    WeakPassword,
    #[error("invalid email or password")]
    InvalidCredentials,
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error(transparent)]
    PasswordHash(#[from] bcrypt::BcryptError),
    #[error("password key derivation failed")]
    PasswordKdf,
}

/// Password strength evaluation translated from upstream `zxcvbn-ts` usage.
/// The Rust `zxcvbn` crate implements the same Dropbox entropy estimator and
/// 0-4 score contract; feedback strings follow its English translation tables.
pub fn evaluate_password_strength(password: &str) -> (u8, String) {
    if password.is_empty() {
        return (0, "Password is empty.".into());
    }
    let result = zxcvbn::zxcvbn(password, &[]);
    let score = result.score().into();
    if score >= 3 {
        return (score, "Password is strong.".into());
    }
    if score >= 2 {
        return (score, "Password is acceptable.".into());
    }
    let feedback = result.feedback();
    let warning = feedback
        .and_then(|feedback| feedback.warning())
        .map(|warning| warning.to_string())
        .unwrap_or_else(|| "Password is too weak.".into());
    let suggestions = feedback
        .map(|feedback| {
            feedback
                .suggestions()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let feedback = if suggestions.is_empty() {
        warning
    } else {
        format!("{warning} {suggestions}")
    };
    (score, feedback)
}

fn scrypt_password_hash(password: &str, salt_hex: &str) -> Result<String, CredentialError> {
    let salt = hex::decode(salt_hex).map_err(|_| CredentialError::PasswordKdf)?;
    let params = scrypt::Params::new(14, 16, 1, 64).map_err(|_| CredentialError::PasswordKdf)?;
    let normalized = password.nfkc().collect::<String>();
    let mut key = [0u8; 64];
    scrypt::scrypt(normalized.as_bytes(), &salt, &params, &mut key)
        .map_err(|_| CredentialError::PasswordKdf)?;
    Ok(hex::encode(key))
}

pub fn hash_password_unchecked(password: &str) -> Result<String, CredentialError> {
    let mut salt = [0u8; 16];
    rand::rng().fill_bytes(&mut salt);
    let salt_hex = hex::encode(salt);
    Ok(format!(
        "{salt_hex}:{}",
        scrypt_password_hash(password, &salt_hex)?
    ))
}

pub fn hash_password(password: &str) -> Result<String, CredentialError> {
    let (score, _) = evaluate_password_strength(password);
    if score < 2 {
        return Err(CredentialError::WeakPassword);
    }
    hash_password_unchecked(password)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, CredentialError> {
    if hash.starts_with("$2") {
        return Ok(bcrypt::verify(password, hash)?);
    }
    let Some((salt, expected_hex)) = hash.split_once(':') else {
        return Err(CredentialError::PasswordKdf);
    };
    let expected = hex::decode(expected_hex).map_err(|_| CredentialError::PasswordKdf)?;
    let actual = hex::decode(scrypt_password_hash(password, salt)?)
        .map_err(|_| CredentialError::PasswordKdf)?;
    Ok(expected.ct_eq(&actual).unwrap_u8() == 1)
}

/// Idempotent first-run admin seeding translated from upstream
/// `ensureAdminSeeded`. Environment passwords are trusted operator input, so
/// this intentionally bypasses interactive password-strength validation.
pub async fn seed_initial_admin(
    pool: &PgPool,
    email: &str,
    password: &str,
    role: &str,
) -> Result<bool, CredentialError> {
    if count_users(pool).await? > 0 {
        return Ok(false);
    }
    let password_hash = hash_password_unchecked(password)?;
    let user_id = generate_better_auth_id();
    let account_id = generate_better_auth_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"INSERT INTO "user" (id,name,email,"emailVerified",role) VALUES ($1,'Admin',$2,true,$3)"#,
    )
    .bind(&user_id)
    .bind(email)
    .bind(role)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#,
    )
    .bind(account_id)
    .bind(&user_id)
    .bind(email)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// Create the first interactive admin account translated from upstream
/// `createAdminAccount`. Returns `false` when any user already exists.
pub async fn create_initial_admin_user(
    pool: &PgPool,
    name: &str,
    email: &str,
    password: &str,
    role: &str,
) -> Result<bool, CredentialError> {
    if count_users(pool).await? > 0 {
        return Ok(false);
    }
    let password_hash = hash_password(password)?;
    let user_id = generate_better_auth_id();
    let account_id = generate_better_auth_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"INSERT INTO "user" (id,name,email,"emailVerified",role) VALUES ($1,$2,$3,false,$4)"#,
    )
    .bind(&user_id)
    .bind(name)
    .bind(email)
    .bind(role)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#,
    )
    .bind(account_id)
    .bind(&user_id)
    .bind(email)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// Migrate a legacy NextAuth user after password verification, translated
/// from upstream `migrateLegacyUserIfNeeded`.
pub async fn migrate_legacy_user_if_needed(
    pool: &PgPool,
    email: &str,
    password: &str,
) -> Result<Option<String>, CredentialError> {
    if email == "admin@worldwideview.local" {
        return Ok(None);
    }
    let better_exists =
        sqlx::query_scalar::<_, bool>(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE email=$1)"#)
            .bind(email)
            .fetch_one(pool)
            .await?;
    if better_exists {
        return Ok(None);
    }
    let Some((legacy_email, legacy_name, legacy_hash, legacy_role)) =
        sqlx::query_as::<_, (String, String, String, String)>(
            r#"SELECT email,name,"hashedPassword",role FROM users WHERE email=$1"#,
        )
        .bind(email)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };
    if !verify_password(password, &legacy_hash).unwrap_or(false) {
        return Ok(None);
    }
    let user_id = generate_better_auth_id();
    let account_id = generate_better_auth_id();
    let password_hash = hash_password_unchecked(password)?;
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"INSERT INTO "user" (id,name,email,"emailVerified",role) VALUES ($1,$2,$3,true,$4)"#,
    )
    .bind(&user_id)
    .bind(legacy_name)
    .bind(&legacy_email)
    .bind(legacy_role)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#,
    )
    .bind(account_id)
    .bind(&user_id)
    .bind(legacy_email)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Some(user_id))
}

/// Demo login-page seeding translated from upstream `seedDemoAdminIfNeeded`.
/// Unlike generic first-run setup, this is keyed by the fixed demo admin email
/// and uses only the legacy demo-secret environment variable.
pub async fn seed_demo_admin_if_needed(
    pool: &PgPool,
    password: &str,
) -> Result<bool, CredentialError> {
    const EMAIL: &str = "admin@worldwideview.local";
    let exists =
        sqlx::query_scalar::<_, bool>(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE email=$1)"#)
            .bind(EMAIL)
            .fetch_one(pool)
            .await?;
    if exists {
        return Ok(false);
    }
    let password_hash = hash_password_unchecked(password)?;
    let user_id = generate_better_auth_id();
    let account_id = generate_better_auth_id();
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"INSERT INTO "user" (id,name,email,"emailVerified",role) VALUES ($1,'Demo Admin',$2,false,'demo-admin')"#,
    )
    .bind(&user_id)
    .bind(EMAIL)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#,
    )
    .bind(account_id)
    .bind(&user_id)
    .bind(EMAIL)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

pub async fn create_user_with_password(
    pool: &PgPool,
    name: &str,
    email: &str,
    password: &str,
    image: Option<&str>,
) -> Result<User, CredentialError> {
    let password_hash = hash_password_unchecked(password)?;
    let user_id = generate_better_auth_id();
    let account_id = generate_better_auth_id();
    let mut tx = pool.begin().await?;
    let user = sqlx::query_as::<_, User>(
        r#"INSERT INTO "user" (id,name,email,image) VALUES ($1,$2,$3,$4)
        RETURNING id,name,email,"emailVerified",image,role,"createdAt","updatedAt""#,
    )
    .bind(&user_id)
    .bind(name)
    .bind(email)
    .bind(image)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(
        r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#,
    )
    .bind(account_id)
    .bind(&user_id)
    .bind(&user_id)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(user)
}

#[derive(FromRow)]
struct CredentialRow {
    #[sqlx(rename = "userId")]
    user_id: String,
    password: Option<String>,
}

/// Credential verification against the Better Auth-compatible `account` table.
/// Missing users, missing credential accounts, malformed hashes, and wrong
/// passwords all collapse to `InvalidCredentials`.
pub async fn authenticate_password(
    pool: &PgPool,
    email: &str,
    password: &str,
) -> Result<String, CredentialError> {
    let row = sqlx::query_as::<_, CredentialRow>(
        r#"SELECT a."userId",a.password FROM account a JOIN "user" u ON u.id=a."userId"
        WHERE u.email=$1 AND a."providerId"='credential'"#,
    )
    .bind(email.to_lowercase())
    .fetch_optional(pool)
    .await?;
    let Some(row) = row else {
        let _ = hash_password_unchecked(password);
        return Err(CredentialError::InvalidCredentials);
    };
    let Some(hash) = row.password else {
        let _ = hash_password_unchecked(password);
        return Err(CredentialError::InvalidCredentials);
    };
    if !verify_password(password, &hash).unwrap_or(false) {
        return Err(CredentialError::InvalidCredentials);
    }
    Ok(row.user_id)
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserApiKeySummary {
    pub id: String,
    pub name: String,
    pub prefix: String,
    #[sqlx(rename = "createdAt")]
    #[serde(rename = "createdAt", with = "crate::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "lastUsedAt")]
    #[serde(rename = "lastUsedAt", with = "crate::serde_millis::option_datetime")]
    pub last_used_at: Option<DateTime<Utc>>,
}

pub async fn list_user_api_keys(
    pool: &PgPool,
    user_id: &str,
) -> Result<Vec<UserApiKeySummary>, sqlx::Error> {
    sqlx::query_as::<_, UserApiKeySummary>(
        r#"SELECT id,name,prefix,"createdAt","lastUsedAt" FROM user_api_keys WHERE "userId"=$1 ORDER BY "createdAt" ASC"#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn count_user_api_keys(pool: &PgPool, user_id: &str) -> Result<i64, sqlx::Error> {
    let row: (i64,) = sqlx::query_as(r#"SELECT count(*) FROM user_api_keys WHERE "userId"=$1"#)
        .bind(user_id)
        .fetch_one(pool)
        .await?;
    Ok(row.0)
}

pub async fn delete_user_api_key(
    pool: &PgPool,
    user_id: &str,
    key_id: &str,
) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(r#"DELETE FROM user_api_keys WHERE id=$1 AND "userId"=$2"#)
            .bind(key_id)
            .bind(user_id)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

#[cfg(test)]
mod password_strength_tests {
    use super::{evaluate_password_strength, hash_password, verify_password};

    #[test]
    fn zxcvbn_contract_scores_empty_common_and_strong_passwords() {
        assert_eq!(evaluate_password_strength("").0, 0);
        assert_eq!(evaluate_password_strength("").1, "Password is empty.");
        let (weak_score, weak_feedback) = evaluate_password_strength("password");
        assert!(weak_score < 2);
        assert!(weak_feedback.contains("common password"));
        let (strong_score, strong_feedback) = evaluate_password_strength("vX7!mQ29#zL84$raP0wE");
        assert!(strong_score >= 3);
        assert_eq!(strong_feedback, "Password is strong.");
    }
    #[test]
    fn better_auth_scrypt_hash_contract_and_legacy_bcrypt_verify() {
        let hash = hash_password("vX7!mQ29#zL84$raP0wE").expect("hash");
        let parts = hash.split(':').collect::<Vec<_>>();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].len(), 32);
        assert_eq!(parts[1].len(), 128);
        assert!(verify_password("vX7!mQ29#zL84$raP0wE", &hash).expect("verify"));
        assert!(!verify_password("wrong", &hash).expect("verify wrong"));
        let legacy = bcrypt::hash("legacy-pass-123", bcrypt::DEFAULT_COST).expect("bcrypt");
        assert!(verify_password("legacy-pass-123", &legacy).expect("legacy verify"));
    }
}
