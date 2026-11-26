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
