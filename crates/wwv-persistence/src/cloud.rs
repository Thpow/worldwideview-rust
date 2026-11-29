use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub subdomain: String,
    #[sqlx(rename = "ownerId")]
    #[serde(rename = "ownerId")]
    pub owner_id: Option<String>,
    pub status: String,
    pub plan: String,
    pub tier: String,
    pub locked: bool,
    #[sqlx(rename = "lockedReason")]
    #[serde(rename = "lockedReason")]
    pub locked_reason: Option<String>,
    #[sqlx(rename = "lockedAt")]
    #[serde(rename = "lockedAt", with = "crate::serde_millis::option_datetime")]
    pub locked_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "tierStampedAt")]
    #[serde(
        rename = "tierStampedAt",
        with = "crate::serde_millis::option_datetime"
    )]
    pub tier_stamped_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "trialEndsAt")]
    #[serde(rename = "trialEndsAt", with = "crate::serde_millis::option_datetime")]
    pub trial_ends_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "createdAt")]
    #[serde(rename = "createdAt", with = "crate::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt", with = "crate::serde_millis::datetime")]
    pub updated_at: DateTime<Utc>,
}

const WORKSPACE_COLS: &str = r#"id,name,subdomain,"ownerId",status,plan,tier,locked,"lockedReason","lockedAt","tierStampedAt","trialEndsAt","createdAt","updatedAt""#;

pub async fn workspace_by_subdomain(
    pool: &PgPool,
    subdomain: &str,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_as::<_, Workspace>(&format!(
        "SELECT {WORKSPACE_COLS} FROM workspaces WHERE subdomain=$1"
    ))
    .bind(subdomain)
    .fetch_optional(pool)
    .await
}

pub async fn workspace_by_id(pool: &PgPool, id: &str) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_as::<_, Workspace>(&format!(
        "SELECT {WORKSPACE_COLS} FROM workspaces WHERE id=$1"
    ))
    .bind(id)
    .fetch_optional(pool)
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct WorkspaceMembershipRow {
    #[sqlx(rename = "workspaceId")]
    #[serde(rename = "workspaceId")]
    pub workspace_id: String,
    pub role: String,
    #[sqlx(rename = "joinedAt")]
    #[serde(rename = "joinedAt", with = "crate::serde_millis::datetime")]
    pub joined_at: DateTime<Utc>,
}

pub async fn workspace_memberships_for_user(
    pool: &PgPool,
    user_id: &str,
) -> Result<Vec<(WorkspaceMembershipRow, Workspace)>, sqlx::Error> {
    let memberships = sqlx::query_as::<_, WorkspaceMembershipRow>(
        r#"SELECT "workspaceId",role,"joinedAt" FROM workspace_members WHERE "userId"=$1 ORDER BY "joinedAt" ASC"#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let mut rows = Vec::with_capacity(memberships.len());
    for membership in memberships {
        if let Some(workspace) = workspace_by_id(pool, &membership.workspace_id).await? {
            rows.push((membership, workspace));
        }
    }
    Ok(rows)
}

pub async fn user_id_by_email(pool: &PgPool, email: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(r#"SELECT id FROM "user" WHERE email=$1"#)
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn user_exists(pool: &PgPool, user_id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(r#"SELECT EXISTS(SELECT 1 FROM "user" WHERE id=$1)"#)
        .bind(user_id)
        .fetch_one(pool)
        .await
}

pub async fn create_cloud_user(
    pool: &PgPool,
    user_id: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(r#"INSERT INTO "user" (id,name,email,"emailVerified") VALUES ($1,$2,$3,true)"#)
        .bind(user_id)
        .bind(email.split('@').next().unwrap_or("user"))
        .bind(email)
        .execute(&mut *tx)
        .await?;
    sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#)
        .bind(Uuid::new_v4().to_string())
        .bind(user_id)
        .bind(email)
        .bind(password_hash)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

pub async fn create_workspace(
    pool: &PgPool,
    name: &str,
    subdomain: &str,
    owner_id: &str,
    tier: &str,
) -> Result<Workspace, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let workspace = sqlx::query_as::<_, Workspace>(&format!(
        r#"INSERT INTO workspaces (id,name,subdomain,"ownerId",status,plan,tier,"tierStampedAt") VALUES ($1,$2,$3,$4,'active','basic',$5,now()) RETURNING {WORKSPACE_COLS}"#
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(name)
    .bind(subdomain)
    .bind(owner_id)
    .bind(tier)
    .fetch_one(&mut *tx)
    .await?;
    sqlx::query(r#"INSERT INTO workspace_members (id,"userId","workspaceId",role) VALUES ($1,$2,$3,'owner')"#)
        .bind(Uuid::new_v4().to_string())
        .bind(owner_id)
        .bind(&workspace.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(workspace)
}

pub async fn delete_workspace(pool: &PgPool, id: &str) -> Result<u64, sqlx::Error> {
    Ok(sqlx::query("DELETE FROM workspaces WHERE id=$1")
        .bind(id)
        .execute(pool)
        .await?
        .rows_affected())
}

pub async fn workspace_setup_completed(
    pool: &PgPool,
    workspace_id: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT EXISTS(
          SELECT 1 FROM workspace_members m
          JOIN "user" u ON u.id=m."userId"
          JOIN account a ON a."userId"=u.id AND a.password IS NOT NULL
          WHERE m."workspaceId"=$1 AND u."emailVerified"=true
        )"#,
    )
    .bind(workspace_id)
    .fetch_one(pool)
    .await
}

pub async fn update_workspace_tier(
    pool: &PgPool,
    id: &str,
    tier: &str,
    release_lock: bool,
) -> Result<Option<Workspace>, sqlx::Error> {
    sqlx::query_as::<_, Workspace>(&format!(
        r#"UPDATE workspaces SET tier=$2,"tierStampedAt"=now(),
        locked=CASE WHEN $3 THEN false ELSE locked END,
        "lockedReason"=CASE WHEN $3 THEN NULL ELSE "lockedReason" END,
        "lockedAt"=CASE WHEN $3 THEN NULL ELSE "lockedAt" END,
        "updatedAt"=now()
        WHERE id=$1 RETURNING {WORKSPACE_COLS}"#
    ))
    .bind(id)
    .bind(tier)
    .bind(release_lock)
    .fetch_optional(pool)
    .await
}

pub async fn create_setup_token(
    pool: &PgPool,
    user_id: &str,
    organization_id: Option<&str>,
) -> Result<String, sqlx::Error> {
    let raw = hex::encode(rand::random::<[u8; 32]>());
    let hash = hex::encode(Sha256::digest(raw.as_bytes()));
    sqlx::query(r#"INSERT INTO setup_tokens (id,"tokenHash","userId","organizationId","expiresAt") VALUES ($1,$2,$3,$4,now()+interval '24 hours')"#)
        .bind(Uuid::new_v4().to_string())
        .bind(hash)
        .bind(user_id)
        .bind(organization_id)
        .execute(pool)
        .await?;
    Ok(raw)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvisionedAccount {
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "organizationId")]
    pub organization_id: String,
    #[serde(rename = "rawToken")]
    pub raw_token: String,
}

fn slug_base(email: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in email.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_owned()
}

fn setup_token_parts(
    user_id: &str,
    organization_id: &str,
) -> (String, String, String, String, String) {
    let raw = hex::encode(rand::random::<[u8; 32]>());
    let hash = hex::encode(Sha256::digest(raw.as_bytes()));
    (
        Uuid::new_v4().to_string(),
        hash,
        user_id.to_owned(),
        organization_id.to_owned(),
        raw,
    )
}

async fn next_available_slug_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    email: &str,
) -> Result<String, sqlx::Error> {
    let base = slug_base(email);
    for attempt in 0..100 {
        let candidate = if attempt == 0 {
            base.clone()
        } else {
            format!("{base}-{attempt}")
        };
        let exists: bool =
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM organization WHERE slug=$1)")
                .bind(&candidate)
                .fetch_one(&mut **tx)
                .await?;
        if !exists {
            return Ok(candidate);
        }
    }
    Ok(format!("{}-{}", base, Uuid::new_v4().simple()))
}

async fn insert_setup_token_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: &str,
    organization_id: &str,
) -> Result<String, sqlx::Error> {
    let (id, hash, user_id, organization_id, raw) = setup_token_parts(user_id, organization_id);
    sqlx::query(r#"INSERT INTO setup_tokens (id,"tokenHash","userId","organizationId","expiresAt") VALUES ($1,$2,$3,$4,now()+interval '24 hours')"#)
        .bind(id)
        .bind(hash)
        .bind(user_id)
        .bind(organization_id)
        .execute(&mut **tx)
        .await?;
    Ok(raw)
}

async fn ensure_credential_account_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    let exists: bool = sqlx::query_scalar(
        r#"SELECT EXISTS(SELECT 1 FROM account WHERE "userId"=$1 AND "providerId"='credential')"#,
    )
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await?;
    if !exists {
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#)
            .bind(Uuid::new_v4().to_string())
            .bind(user_id)
            .bind(email)
            .bind(password_hash)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

async fn provision_existing_account(
    pool: &PgPool,
    email: &str,
    name: &str,
) -> Result<Option<ProvisionedAccount>, sqlx::Error> {
    let placeholder = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let password_hash = crate::hash_password(&placeholder)
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    for _attempt in 0..3 {
        let mut tx = pool.begin().await?;
        let user_id = match sqlx::query_scalar::<_, String>(
            r#"SELECT id FROM "user" WHERE email=$1 FOR UPDATE"#,
        )
        .bind(email)
        .fetch_optional(&mut *tx)
        .await?
        {
            Some(id) => id,
            None => {
                tx.rollback().await?;
                return Ok(None);
            }
        };
        let membership_ids = sqlx::query_scalar::<_, String>(
            r#"SELECT "organizationId" FROM member WHERE "userId"=$1 ORDER BY "createdAt" ASC"#,
        )
        .bind(&user_id)
        .fetch_all(&mut *tx)
        .await?;
        let mut organization_id = None;
        for candidate in membership_ids {
            let live: bool =
                sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM organization WHERE id=$1)")
                    .bind(&candidate)
                    .fetch_one(&mut *tx)
                    .await?;
            if live {
                organization_id = Some(candidate);
                break;
            }
        }
        if organization_id.is_none() {
            let slug = next_available_slug_tx(&mut tx, email).await?;
            let org_id = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO organization (id,name,slug) VALUES ($1,$2,$3)")
                .bind(&org_id)
                .bind(format!("{name}'s Workspace"))
                .bind(slug)
                .execute(&mut *tx)
                .await?;
            sqlx::query(r#"INSERT INTO member (id,"organizationId","userId",role) VALUES ($1,$2,$3,'owner')"#)
                .bind(Uuid::new_v4().to_string())
                .bind(&org_id)
                .bind(&user_id)
                .execute(&mut *tx)
                .await?;
            organization_id = Some(org_id);
        }
        let organization_id = organization_id.expect("organization assigned");
        ensure_credential_account_tx(&mut tx, &user_id, email, &password_hash).await?;
        let raw_token = insert_setup_token_tx(&mut tx, &user_id, &organization_id).await?;
        tx.commit().await?;
        return Ok(Some(ProvisionedAccount {
            user_id,
            organization_id,
            raw_token,
        }));
    }
    Ok(None)
}

pub async fn provision_account(
    pool: &PgPool,
    email: &str,
    name: &str,
) -> Result<Option<ProvisionedAccount>, sqlx::Error> {
    if user_id_by_email(pool, email).await?.is_some() {
        return provision_existing_account(pool, email, name).await;
    }
    let placeholder = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let password_hash = crate::hash_password(&placeholder)
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    for _attempt in 0..3 {
        let mut tx = pool.begin().await?;
        let user_id = Uuid::new_v4().to_string();
        let created = sqlx::query(r#"INSERT INTO "user" (id,name,email,"emailVerified",role) VALUES ($1,$2,$3,false,'user')"#)
            .bind(&user_id)
            .bind(name)
            .bind(email)
            .execute(&mut *tx)
            .await;
        if let Err(error) = created {
            tx.rollback().await?;
            if error
                .as_database_error()
                .and_then(|db| db.code().map(|code| code == "23505"))
                .unwrap_or(false)
            {
                return provision_existing_account(pool, email, name).await;
            }
            return Err(error);
        }
        ensure_credential_account_tx(&mut tx, &user_id, email, &password_hash).await?;
        let slug = next_available_slug_tx(&mut tx, email).await?;
        let organization_id = Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO organization (id,name,slug) VALUES ($1,$2,$3)")
            .bind(&organization_id)
            .bind(format!("{name}'s Workspace"))
            .bind(slug)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            r#"INSERT INTO member (id,"organizationId","userId",role) VALUES ($1,$2,$3,'owner')"#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&organization_id)
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
        let raw_token = insert_setup_token_tx(&mut tx, &user_id, &organization_id).await?;
        tx.commit().await?;
        return Ok(Some(ProvisionedAccount {
            user_id,
            organization_id,
            raw_token,
        }));
    }
    Ok(None)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SetupTokenRecord {
    pub id: String,
    #[serde(rename = "userId")]
    pub user_id: String,
    #[serde(rename = "organizationId")]
    pub organization_id: Option<String>,
}

fn setup_token_hash(raw_token: &str) -> String {
    hex::encode(Sha256::digest(raw_token.as_bytes()))
}

pub async fn validate_setup_token(
    pool: &PgPool,
    raw_token: &str,
) -> Result<Option<SetupTokenRecord>, sqlx::Error> {
    sqlx::query_as::<_, (String, String, Option<String>)>(
        r#"SELECT id,"userId","organizationId" FROM setup_tokens WHERE "tokenHash"=$1 AND "usedAt" IS NULL AND "expiresAt" > now()"#,
    )
    .bind(setup_token_hash(raw_token))
    .fetch_optional(pool)
    .await
    .map(|row| {
        row.map(|(id, user_id, organization_id)| SetupTokenRecord {
            id,
            user_id,
            organization_id,
        })
    })
}

pub async fn consume_setup_token(
    pool: &PgPool,
    raw_token: &str,
) -> Result<Option<SetupTokenRecord>, sqlx::Error> {
    sqlx::query_as::<_, (String, String, Option<String>)>(
        r#"UPDATE setup_tokens SET "usedAt"=now() WHERE "tokenHash"=$1 AND "usedAt" IS NULL AND "expiresAt" > now() RETURNING id,"userId","organizationId""#,
    )
    .bind(setup_token_hash(raw_token))
    .fetch_optional(pool)
    .await
    .map(|row| {
        row.map(|(id, user_id, organization_id)| SetupTokenRecord {
            id,
            user_id,
            organization_id,
        })
    })
}

pub async fn user_email_by_id(pool: &PgPool, user_id: &str) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(r#"SELECT email FROM "user" WHERE id=$1"#)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

pub async fn organization_name_by_id(
    pool: &PgPool,
    organization_id: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM organization WHERE id=$1")
        .bind(organization_id)
        .fetch_optional(pool)
        .await
}

/// Atomically activate a provisioned cloud user, translated from upstream
/// `activateProvisionedAccount`'s Prisma transaction.
pub async fn activate_provisioned_user(
    pool: &PgPool,
    user_id: &str,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"UPDATE "user" SET name=$2,email=$3,"emailVerified"=true,"updatedAt"=now() WHERE id=$1"#,
    )
    .bind(user_id)
    .bind(name)
    .bind(email)
    .execute(&mut *tx)
    .await?;
    let updated = sqlx::query(
        r#"UPDATE account SET password=$2 WHERE "userId"=$1 AND "providerId"='credential'"#,
    )
    .bind(user_id)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#)
            .bind(Uuid::new_v4().to_string())
            .bind(user_id)
            .bind(email)
            .bind(password_hash)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}

pub async fn activate_credential_account(
    pool: &PgPool,
    user_id: &str,
    email: &str,
    password_hash: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    let updated = sqlx::query(
        r#"UPDATE account SET password=$3 WHERE "userId"=$1 AND "providerId"='credential'"#,
    )
    .bind(user_id)
    .bind(email)
    .bind(password_hash)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    if updated == 0 {
        sqlx::query(r#"INSERT INTO account (id,"userId","accountId","providerId",password) VALUES ($1,$2,$3,'credential',$4)"#)
            .bind(Uuid::new_v4().to_string())
            .bind(user_id)
            .bind(email)
            .bind(password_hash)
            .execute(&mut *tx)
            .await?;
    }
    sqlx::query(r#"UPDATE "user" SET "emailVerified"=true,"updatedAt"=now() WHERE id=$1"#)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TierLockEffect {
    Released,
    Locked,
    Unchanged,
}

#[derive(Debug, Clone)]
pub struct TierLockDecision {
    pub workspace_effect: TierLockEffect,
    pub pending_lock_at: Option<DateTime<Utc>>,
    pub pending_lock_reason: Option<String>,
    pub locked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default)]
pub struct PriorTierState {
    pub tier: String,
    pub status: String,
    pub period_ends_at: Option<DateTime<Utc>>,
    pub pending_lock_at: Option<DateTime<Utc>>,
    pub pending_lock_reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct IncomingTierState {
    pub tier: String,
    pub status: String,
    pub period_ends_at: Option<Option<DateTime<Utc>>>,
}

pub fn tier_rank_for_lock(tier: &str, status: &str) -> i32 {
    let effective = if matches!(status, "canceled" | "suspended") {
        "free"
    } else {
        tier
    };
    match effective {
        "beta_tester" => 1,
        "early_access" => 2,
        "pro" => 3,
        "team" => 4,
        "enterprise" => 5,
        _ => 0,
    }
}

pub fn decide_tier_lock(
    previous: Option<&PriorTierState>,
    incoming: &IncomingTierState,
    now: DateTime<Utc>,
) -> TierLockDecision {
    let previous_tier = previous.map(|p| p.tier.as_str()).unwrap_or("free");
    let previous_status = previous.map(|p| p.status.as_str()).unwrap_or("active");
    let previous_rank = tier_rank_for_lock(previous_tier, previous_status);
    let incoming_status = if incoming.status.is_empty() {
        "active"
    } else {
        incoming.status.as_str()
    };
    let incoming_rank = tier_rank_for_lock(&incoming.tier, incoming_status);
    if incoming_status == "past_due" || incoming_rank > previous_rank {
        return TierLockDecision {
            workspace_effect: TierLockEffect::Released,
            pending_lock_at: None,
            pending_lock_reason: None,
            locked_at: None,
        };
    }
    let paid_through = match incoming.period_ends_at {
        None => previous.and_then(|p| p.period_ends_at),
        Some(value) => value,
    }
    .filter(|value| *value > now);
    if incoming_rank < previous_rank {
        let grace_deadline = previous
            .and_then(|p| p.pending_lock_at)
            .unwrap_or_else(|| now + chrono::Duration::days(14));
        let pending_lock_at = paid_through.map_or(grace_deadline, |p| p.max(grace_deadline));
        let paid_note = paid_through
            .map(|p| format!(" The subscription is paid through {}.", p.to_rfc3339()))
            .unwrap_or_default();
        return TierLockDecision {
            workspace_effect: TierLockEffect::Released,
            pending_lock_at: Some(pending_lock_at),
            pending_lock_reason: Some(format!(
                "Tier downgraded from {previous_tier} ({previous_status}) to {} ({incoming_status}).{paid_note} Workspaces lock after {} unless the tier is restored.",
                incoming.tier,
                pending_lock_at.to_rfc3339(),
            )),
            locked_at: None,
        };
    }
    let Some(armed) = previous.and_then(|p| p.pending_lock_at) else {
        return TierLockDecision {
            workspace_effect: TierLockEffect::Unchanged,
            pending_lock_at: None,
            pending_lock_reason: previous.and_then(|p| p.pending_lock_reason.clone()),
            locked_at: None,
        };
    };
    let pending_lock_at = paid_through.map_or(armed, |p| p.max(armed));
    if now < pending_lock_at {
        return TierLockDecision {
            workspace_effect: TierLockEffect::Unchanged,
            pending_lock_at: Some(pending_lock_at),
            pending_lock_reason: previous.and_then(|p| p.pending_lock_reason.clone()),
            locked_at: None,
        };
    }
    TierLockDecision {
        workspace_effect: TierLockEffect::Locked,
        pending_lock_at: None,
        pending_lock_reason: previous
            .and_then(|p| p.pending_lock_reason.clone())
            .or_else(|| {
                Some("Tier downgrade grace period expired. Re-upgrade to restore access.".into())
            }),
        locked_at: Some(now),
    }
}

#[derive(Debug, Clone)]
pub struct OrgTierRow {
    pub tier: String,
    pub status: String,
    pub trial_ends_at: Option<DateTime<Utc>>,
    pub period_ends_at: Option<DateTime<Utc>>,
    pub pending_lock_at: Option<DateTime<Utc>>,
    pub pending_lock_reason: Option<String>,
}

async fn org_tier_row_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    organization_id: &str,
) -> Result<Option<OrgTierRow>, sqlx::Error> {
    sqlx::query_as::<_, (String, String, Option<DateTime<Utc>>, Option<DateTime<Utc>>, Option<DateTime<Utc>>, Option<String>)>(
        r#"SELECT tier,status,"trialEndsAt","periodEndsAt","pendingLockAt","pendingLockReason" FROM org_tiers WHERE "organizationId"=$1 FOR UPDATE"#,
    ).bind(organization_id).fetch_optional(&mut **tx).await.map(|row|row.map(|(tier,status,trial_ends_at,period_ends_at,pending_lock_at,pending_lock_reason)|OrgTierRow{tier,status,trial_ends_at,period_ends_at,pending_lock_at,pending_lock_reason}))
}

async fn apply_workspace_effect_tx(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    organization_id: &str,
    decision: &TierLockDecision,
) -> Result<(bool, u64), sqlx::Error> {
    if decision.workspace_effect == TierLockEffect::Unchanged {
        return Ok((true, 0));
    }
    let owner_ids = sqlx::query_scalar::<_, String>(
        r#"SELECT "userId" FROM member WHERE "organizationId"=$1 AND role='owner'"#,
    )
    .bind(organization_id)
    .fetch_all(&mut **tx)
    .await?;
    if owner_ids.is_empty() {
        return Ok((false, 0));
    }
    let affected = if decision.workspace_effect == TierLockEffect::Locked {
        sqlx::query(
            r#"UPDATE workspaces SET locked=true,"lockedReason"=$2,"lockedAt"=$3,"updatedAt"=now() WHERE "ownerId"=ANY($1) AND locked=false"#,
        )
        .bind(&owner_ids)
        .bind(decision.pending_lock_reason.clone())
        .bind(decision.locked_at)
        .execute(&mut **tx)
        .await?
        .rows_affected()
    } else {
        sqlx::query(
            r#"UPDATE workspaces SET locked=false,"lockedReason"=NULL,"lockedAt"=NULL,"updatedAt"=now() WHERE "ownerId"=ANY($1)"#,
        )
        .bind(&owner_ids)
        .execute(&mut **tx)
        .await?
        .rows_affected()
    };
    Ok((true, affected))
}

#[derive(Debug, Clone)]
pub struct TierEvaluationResult {
    pub decision: TierLockDecision,
    pub affected: u64,
    pub applied: bool,
}

pub async fn evaluate_org_tier(
    pool: &PgPool,
    organization_id: &str,
    incoming: IncomingTierState,
    trial_ends_at: Option<DateTime<Utc>>,
) -> Result<TierEvaluationResult, sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL SERIALIZABLE")
        .execute(&mut *tx)
        .await?;
    let stored = org_tier_row_tx(&mut tx, organization_id).await?;
    let prior = stored.as_ref().map(|row| PriorTierState {
        tier: row.tier.clone(),
        status: row.status.clone(),
        period_ends_at: row.period_ends_at,
        pending_lock_at: row.pending_lock_at,
        pending_lock_reason: row.pending_lock_reason.clone(),
    });
    let decision = decide_tier_lock(prior.as_ref(), &incoming, Utc::now());
    let (applied, affected) =
        apply_workspace_effect_tx(&mut tx, organization_id, &decision).await?;
    let deadline_consumed = decision.workspace_effect != TierLockEffect::Locked || applied;
    let persisted_pending_at = if deadline_consumed {
        decision.pending_lock_at
    } else {
        prior.as_ref().and_then(|p| p.pending_lock_at)
    };
    let persisted_pending_reason = if deadline_consumed {
        decision.pending_lock_reason.clone()
    } else {
        prior.as_ref().and_then(|p| p.pending_lock_reason.clone())
    };
    let period_end = match incoming.period_ends_at {
        None => stored.as_ref().and_then(|row| row.period_ends_at),
        Some(value) => value,
    };
    sqlx::query(
        r#"INSERT INTO org_tiers (id,"organizationId",tier,status,"trialEndsAt","periodEndsAt","pendingLockAt","pendingLockReason")
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        ON CONFLICT ("organizationId") DO UPDATE SET tier=$3,status=$4,"trialEndsAt"=$5,"periodEndsAt"=$6,"pendingLockAt"=$7,"pendingLockReason"=$8,"updatedAt"=now()"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(organization_id)
    .bind(&incoming.tier)
    .bind(if incoming.status.is_empty(){"active"}else{incoming.status.as_str()})
    .bind(trial_ends_at)
    .bind(period_end)
    .bind(persisted_pending_at)
    .bind(persisted_pending_reason)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(TierEvaluationResult {
        decision,
        affected,
        applied,
    })
}

pub async fn resolve_org_id_by_email(
    pool: &PgPool,
    email: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT m."organizationId" FROM member m JOIN "user" u ON u.id=m."userId" WHERE lower(u.email)=lower($1) ORDER BY m."createdAt" ASC LIMIT 1"#,
    ).bind(email).fetch_optional(pool).await
}

pub async fn get_org_tier(pool: &PgPool, organization_id: &str) -> Result<OrgTierRow, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let row = org_tier_row_tx(&mut tx, organization_id).await?;
    tx.rollback().await?;
    Ok(row.unwrap_or(OrgTierRow {
        tier: "free".into(),
        status: "active".into(),
        trial_ends_at: None,
        period_ends_at: None,
        pending_lock_at: None,
        pending_lock_reason: None,
    }))
}

pub async fn count_org_instances(pool: &PgPool, organization_id: &str) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT count(*) FROM workspaces WHERE "ownerId" IN (SELECT "userId" FROM member WHERE "organizationId"=$1 AND role='owner')"#,
    ).bind(organization_id).fetch_one(pool).await
}

pub async fn due_tier_lock_organizations(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT "organizationId" FROM org_tiers WHERE "pendingLockAt" <= now() ORDER BY "pendingLockAt" ASC LIMIT $1"#,
    ).bind(limit).fetch_all(pool).await
}

pub async fn active_org_for_session_token(
    pool: &PgPool,
    token: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar(
        r#"SELECT COALESCE(s."activeOrganizationId",(SELECT m."organizationId" FROM member m WHERE m."userId"=s."userId" ORDER BY m."createdAt" ASC LIMIT 1)) FROM session s WHERE s.token=$1 AND s."expiresAt" > now()"#,
    ).bind(token).fetch_optional(pool).await
}
