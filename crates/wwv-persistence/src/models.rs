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
    #[serde(rename = "lastSeen", with = "crate::serde_millis::datetime")]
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
          label=EXCLUDED.label,"pluginId"=EXCLUDED."pluginId","pluginName"=EXCLUDED."pluginName","lastSeen"=now()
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

pub async fn update_favorite(
    pool: &PgPool,
    user_id: &str,
    entity_id: &str,
    label: Option<&str>,
    notes: Option<&str>,
) -> Result<Option<Favorite>, sqlx::Error> {
    sqlx::query_as::<_, Favorite>(
        r#"UPDATE favorites SET
          label=COALESCE($3,label),notes=COALESCE($4,notes)
        WHERE "userId"=$1 AND "entityId"=$2
        RETURNING id,"tenantId","entityId","pluginId",label,"pluginName","lastSeen","userId",notes"#,
    )
    .bind(user_id)
    .bind(entity_id)
    .bind(label)
    .bind(notes)
    .fetch_optional(pool)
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
    #[serde(rename = "installedAt", with = "crate::serde_millis::datetime")]
    pub installed_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt", with = "crate::serde_millis::datetime")]
    pub updated_at: DateTime<Utc>,
}

pub async fn installed_plugin_exists(pool: &PgPool, plugin_id: &str) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        r#"SELECT EXISTS(SELECT 1 FROM installed_plugins WHERE "pluginId"=$1)"#,
    )
    .bind(plugin_id)
    .fetch_one(pool)
    .await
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

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AlertRule {
    pub id: String,
    #[sqlx(rename = "userId")]
    #[serde(rename = "userId")]
    pub user_id: String,
    #[sqlx(rename = "pluginId")]
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    pub name: String,
    pub condition: serde_json::Value,
    pub enabled: bool,
    #[sqlx(rename = "createdAt")]
    #[serde(rename = "createdAt", with = "crate::serde_millis::datetime")]
    pub created_at: DateTime<Utc>,
    #[sqlx(rename = "updatedAt")]
    #[serde(rename = "updatedAt", with = "crate::serde_millis::datetime")]
    pub updated_at: DateTime<Utc>,
}

const ALERT_RULE_COLS: &str =
    r#"id,"userId","pluginId",name,condition,enabled,"createdAt","updatedAt""#;

pub async fn list_alert_rules(pool: &PgPool, user_id: &str) -> Result<Vec<AlertRule>, sqlx::Error> {
    sqlx::query_as::<_, AlertRule>(&format!(
        "SELECT {ALERT_RULE_COLS} FROM alert_rules WHERE \"userId\"=$1 ORDER BY \"createdAt\" DESC"
    ))
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn create_alert_rule(
    pool: &PgPool,
    user_id: &str,
    plugin_id: &str,
    name: &str,
    condition: serde_json::Value,
) -> Result<AlertRule, sqlx::Error> {
    sqlx::query_as::<_, AlertRule>(&format!(
        "INSERT INTO alert_rules (id,\"userId\",\"pluginId\",name,condition) VALUES ($1,$2,$3,$4,$5) RETURNING {ALERT_RULE_COLS}"
    ))
    .bind(Uuid::new_v4().to_string())
    .bind(user_id)
    .bind(plugin_id)
    .bind(name)
    .bind(condition)
    .fetch_one(pool)
    .await
}

pub async fn update_alert_rule(
    pool: &PgPool,
    user_id: &str,
    id: &str,
    enabled: Option<bool>,
    name: Option<&str>,
    condition: Option<serde_json::Value>,
) -> Result<Option<AlertRule>, sqlx::Error> {
    let current = sqlx::query_as::<_, AlertRule>(&format!(
        "SELECT {ALERT_RULE_COLS} FROM alert_rules WHERE id=$1 AND \"userId\"=$2"
    ))
    .bind(id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let Some(current) = current else {
        return Ok(None);
    };
    sqlx::query_as::<_, AlertRule>(&format!(
        "UPDATE alert_rules SET enabled=$3,name=$4,condition=$5,\"updatedAt\"=now() WHERE id=$1 AND \"userId\"=$2 RETURNING {ALERT_RULE_COLS}"
    ))
    .bind(id)
    .bind(user_id)
    .bind(enabled.unwrap_or(current.enabled))
    .bind(name.unwrap_or(&current.name))
    .bind(condition.unwrap_or(current.condition))
    .fetch_optional(pool)
    .await
}

pub async fn delete_alert_rule(pool: &PgPool, user_id: &str, id: &str) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(r#"DELETE FROM alert_rules WHERE id=$1 AND "userId"=$2"#)
            .bind(id)
            .bind(user_id)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub async fn alert_rule_exists(
    pool: &PgPool,
    user_id: &str,
    id: &str,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) =
        sqlx::query_as(r#"SELECT EXISTS(SELECT 1 FROM alert_rules WHERE id=$1 AND "userId"=$2)"#)
            .bind(id)
            .bind(user_id)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AlertEvent {
    pub id: String,
    #[sqlx(rename = "ruleId")]
    #[serde(rename = "ruleId")]
    pub rule_id: String,
    #[sqlx(rename = "pluginId")]
    #[serde(rename = "pluginId")]
    pub plugin_id: String,
    #[sqlx(rename = "entityId")]
    #[serde(rename = "entityId")]
    pub entity_id: Option<String>,
    pub summary: String,
    #[sqlx(rename = "matchedAt")]
    #[serde(rename = "matchedAt", with = "crate::serde_millis::datetime")]
    pub matched_at: DateTime<Utc>,
}

pub async fn recent_alert_event_exists(
    pool: &PgPool,
    rule_id: &str,
    entity_id: Option<&str>,
    window_secs: i64,
) -> Result<bool, sqlx::Error> {
    let row: (bool,) = sqlx::query_as(
        r#"SELECT EXISTS(SELECT 1 FROM alert_events WHERE "ruleId"=$1 AND "entityId" IS NOT DISTINCT FROM $2 AND "matchedAt" >= now() - ($3::text || ' seconds')::interval)"#,
    ).bind(rule_id).bind(entity_id).bind(window_secs).fetch_one(pool).await?;
    Ok(row.0)
}

pub async fn get_alert_rule_condition(
    pool: &PgPool,
    user_id: &str,
    id: &str,
) -> Result<Option<serde_json::Value>, sqlx::Error> {
    let row: Option<(serde_json::Value,)> =
        sqlx::query_as(r#"SELECT condition FROM alert_rules WHERE id=$1 AND "userId"=$2"#)
            .bind(id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    Ok(row.map(|r| r.0))
}

pub async fn list_enabled_alert_rules(pool: &PgPool) -> Result<Vec<AlertRule>, sqlx::Error> {
    sqlx::query_as::<_, AlertRule>(&format!(
        "SELECT {ALERT_RULE_COLS} FROM alert_rules WHERE enabled=true"
    ))
    .fetch_all(pool)
    .await
}

pub async fn list_alert_events_for_user(
    pool: &PgPool,
    user_id: &str,
    limit: i64,
) -> Result<Vec<AlertEvent>, sqlx::Error> {
    sqlx::query_as::<_, AlertEvent>(
        r#"SELECT e.id,e."ruleId",e."pluginId",e."entityId",e.summary,e."matchedAt"
        FROM alert_events e JOIN alert_rules r ON r.id=e."ruleId"
        WHERE r."userId"=$1 ORDER BY e."matchedAt" DESC LIMIT $2"#,
    )
    .bind(user_id)
    .bind(limit.clamp(1, 500))
    .fetch_all(pool)
    .await
}

pub async fn create_alert_event(
    pool: &PgPool,
    rule_id: &str,
    plugin_id: &str,
    entity_id: Option<&str>,
    summary: &str,
) -> Result<AlertEvent, sqlx::Error> {
    sqlx::query_as::<_, AlertEvent>(
        r#"INSERT INTO alert_events (id,"ruleId","pluginId","entityId",summary) VALUES ($1,$2,$3,$4,$5)
        RETURNING id,"ruleId","pluginId","entityId",summary,"matchedAt""#,
    )
    .bind(Uuid::new_v4().to_string())
    .bind(rule_id)
    .bind(plugin_id)
    .bind(entity_id)
    .bind(summary)
    .fetch_one(pool)
    .await
}

pub async fn marketplace_upsert_plugin(
    pool: &PgPool,
    plugin_id: &str,
    version: &str,
    config: Option<&str>,
) -> Result<InstalledPlugin, sqlx::Error> {
    if let Some(existing) = sqlx::query_as::<_, InstalledPlugin>(
        r#"SELECT id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt" FROM installed_plugins WHERE "pluginId"=$1 LIMIT 1"#,
    ).bind(plugin_id).fetch_optional(pool).await? {
        return sqlx::query_as::<_, InstalledPlugin>(
            r#"UPDATE installed_plugins SET version=$2,config=COALESCE($3,config),enabled=true,"updatedAt"=now() WHERE id=$1
            RETURNING id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt""#,
        ).bind(existing.id).bind(version).bind(config).fetch_one(pool).await;
    }
    sqlx::query_as::<_, InstalledPlugin>(
        r#"INSERT INTO installed_plugins (id,"pluginId",version,config,enabled) VALUES ($1,$2,$3,$4,true)
        RETURNING id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt""#,
    ).bind(Uuid::new_v4().to_string()).bind(plugin_id).bind(version).bind(config.unwrap_or("{}")).fetch_one(pool).await
}

pub async fn marketplace_uninstall_plugin(
    pool: &PgPool,
    plugin_id: &str,
) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(r#"DELETE FROM installed_plugins WHERE "pluginId"=$1"#)
            .bind(plugin_id)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}

pub async fn marketplace_set_enabled(
    pool: &PgPool,
    plugin_id: &str,
    enabled: bool,
    create_missing: bool,
) -> Result<u64, sqlx::Error> {
    let rows = sqlx::query(
        r#"UPDATE installed_plugins SET enabled=$2,"updatedAt"=now() WHERE "pluginId"=$1"#,
    )
    .bind(plugin_id)
    .bind(enabled)
    .execute(pool)
    .await?
    .rows_affected();
    if rows == 0 && create_missing && !enabled {
        sqlx::query(r#"INSERT INTO installed_plugins (id,"pluginId",version,config,enabled) VALUES ($1,$2,'built-in','{}',false)"#)
            .bind(Uuid::new_v4().to_string()).bind(plugin_id).execute(pool).await?;
        return Ok(1);
    }
    Ok(rows)
}

pub async fn marketplace_enabled_plugins(
    pool: &PgPool,
) -> Result<Vec<InstalledPlugin>, sqlx::Error> {
    sqlx::query_as::<_, InstalledPlugin>(
        r#"SELECT id,"tenantId","pluginId",version,config,enabled,"installedAt","updatedAt" FROM installed_plugins WHERE enabled=true ORDER BY "installedAt" DESC"#,
    ).fetch_all(pool).await
}

pub async fn insert_cross_service_nonce(
    pool: &PgPool,
    nonce: &str,
    expires_at: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(r#"INSERT INTO cross_service_nonces (id,nonce,"expiresAt") VALUES ($1,$2,$3)"#)
        .bind(Uuid::new_v4().to_string())
        .bind(nonce)
        .bind(expires_at)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_expired_cross_service_nonces(pool: &PgPool) -> Result<u64, sqlx::Error> {
    Ok(
        sqlx::query(r#"DELETE FROM cross_service_nonces WHERE "expiresAt" < now()"#)
            .execute(pool)
            .await?
            .rows_affected(),
    )
}
