use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Favorite {
    pub id: String,
    #[sqlx(rename = "tenantId")]
    #[serde(rename = "tenantId")]
    pub tenant_id: Option<String>,
    #[sqlx(rename = "entityId")]
    #[serde(rename = "entityId")]
    pub entity_id: String,
    #[sqlx(rename = "pluginId")]
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    pub label: String,
    #[sqlx(rename = "pluginName")]
    #[serde(rename = "pluginName")]
    pub plugin_name: String,
    #[sqlx(rename = "lastSeen")]
    #[serde(rename = "lastSeen")]
    pub last_seen: DateTime<Utc>,
    #[sqlx(rename = "userId")]
    #[serde(rename = "userId")]
    pub user_id: String,
    pub notes: Option<String>,
}

pub async fn upsert_favorite(
    pool: &PgPool,
    user_id: &str,
    tenant_id: Option<&str>,
    entity_id: &str,
    plugin_id: &str,
    label: &str,
    plugin_name: &str,
    notes: Option<&str>,
) -> Result<Favorite, sqlx::Error> {
    sqlx::query_as::<_, Favorite>(
        r#"INSERT INTO favorites (id,"tenantId","entityId","pluginId",label,"pluginName","userId",notes)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
        ON CONFLICT ("userId","entityId") DO UPDATE SET
          label=EXCLUDED.label,"pluginName"=EXCLUDED."pluginName",notes=EXCLUDED.notes,"lastSeen"=now()
        RETURNING id,"tenantId","entityId","pluginId",label,"pluginName","lastSeen","userId",notes"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tenant_id)
    .bind(entity_id)
    .bind(plugin_id)
    .bind(label)
    .bind(plugin_name)
    .bind(user_id)
    .bind(notes)
    .fetch_one(pool)
    .await
}

pub async fn list_favorites(
    pool: &PgPool,
    user_id: &str,
    tenant_id: Option<&str>,
) -> Result<Vec<Favorite>, sqlx::Error> {
    sqlx::query_as::<_, Favorite>(
        r#"SELECT id,"tenantId","entityId","pluginId",label,"pluginName","lastSeen","userId",notes
        FROM favorites WHERE "userId"=$1 AND ("tenantId" IS NOT DISTINCT FROM $2) ORDER BY "lastSeen" DESC"#,
    )
    .bind(user_id)
    .bind(tenant_id)
    .fetch_all(pool)
    .await
}

pub async fn delete_favorite(
    pool: &PgPool,
    user_id: &str,
    entity_id: &str,
) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(r#"DELETE FROM favorites WHERE "userId"=$1 AND "entityId"=$2"#)
            .bind(user_id)
            .bind(entity_id)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Setting {
    pub id: String,
    #[sqlx(rename = "tenantId")]
    #[serde(rename = "tenantId")]
    pub tenant_id: Option<String>,
    pub key: String,
    pub value: String,
}

pub async fn upsert_setting(
    pool: &PgPool,
    tenant_id: Option<&str>,
    key: &str,
    value: &str,
) -> Result<Setting, sqlx::Error> {
    sqlx::query_as::<_, Setting>(
        r#"INSERT INTO settings (id,"tenantId",key,value) VALUES ($1,$2,$3,$4)
        ON CONFLICT ("tenantId",key) DO UPDATE SET value=EXCLUDED.value
        RETURNING id,"tenantId",key,value"#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tenant_id)
    .bind(key)
    .bind(value)
    .fetch_one(pool)
    .await
}

pub async fn list_settings(
    pool: &PgPool,
    tenant_id: Option<&str>,
) -> Result<Vec<Setting>, sqlx::Error> {
    sqlx::query_as::<_, Setting>(
        r#"SELECT id,"tenantId",key,value FROM settings WHERE "tenantId" IS NOT DISTINCT FROM $1 ORDER BY key"#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct InstalledPlugin {
    pub id: String,
    #[sqlx(rename = "tenantId")]
    #[serde(rename = "tenantId")]
    pub tenant_id: Option<String>,
    #[sqlx(rename = "pluginId")]
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    pub version: String,
    pub config: String,
    pub enabled: bool,
    #[sqlx(rename = "installedAt")]
    #[serde(rename = "installedAt")]
    pub installed_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

pub async fn upsert_installed_plugin(
    pool: &PgPool,
    tenant_id: Option<&str>,
    plugin_id: &str,
    version: &str,
    config: &str,
    enabled: bool,
) -> Result<InstalledPlugin, sqlx::Error> {
    sqlx::query_as::<_, InstalledPlugin>(
        r#"INSERT INTO installed_plugins (id,"tenantId","pluginId",version,config,enabled)
        VALUES ($1,$2,$3,$4,$5,$6)
        ON CONFLICT ("tenantId","pluginId") DO UPDATE SET
          version=EXCLUDED.version,config=EXCLUDED.config,enabled=EXCLUDED.enabled,"updatedAt"=now()
        RETURNING id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt""#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(tenant_id)
    .bind(plugin_id)
    .bind(version)
    .bind(config)
    .bind(enabled)
    .fetch_one(pool)
    .await
}

pub async fn list_installed_plugins(
    pool: &PgPool,
    tenant_id: Option<&str>,
) -> Result<Vec<InstalledPlugin>, sqlx::Error> {
    sqlx::query_as::<_, InstalledPlugin>(
        r#"SELECT id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt"
        FROM installed_plugins WHERE "tenantId" IS NOT DISTINCT FROM $1 ORDER BY "installedAt""#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
}
