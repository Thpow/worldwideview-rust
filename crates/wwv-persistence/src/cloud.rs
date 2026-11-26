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
    #[serde(rename = "lockedAt")]
    pub locked_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "tierStampedAt")]
    #[serde(rename = "tierStampedAt")]
    pub tier_stamped_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "trialEndsAt")]
    #[serde(rename = "trialEndsAt")]
    pub trial_ends_at: Option<DateTime<Utc>>,
    #[sqlx(rename = "createdAt")]
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt")]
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
    #[serde(rename = "joinedAt")]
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
