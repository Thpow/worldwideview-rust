use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit};
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use crate::{BrokerAuditEvent, BrokerOrderRecord};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobinhoodCredential {
    pub client_id: String,
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

fn encryption_key() -> Result<Vec<u8>, String> {
    let master = std::env::var("ENCRYPTION_MASTER_KEY").map_err(|_| {
        "ENCRYPTION_MASTER_KEY env var is required for broker credential persistence".to_owned()
    })?;
    Ok(Sha256::digest(master.as_bytes()).to_vec())
}

pub fn encrypt_secret(plain_text: &str) -> Result<(String, String, String), String> {
    let key = encryption_key()?;
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::fill(&mut salt);
    rand::fill(&mut nonce_bytes);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "invalid encryption key")?;
    let encrypted = cipher
        .encrypt(&nonce_bytes.into(), plain_text.as_bytes())
        .map_err(|_| "credential encryption failed")?;
    if encrypted.len() < 16 {
        return Err("credential encryption failed".into());
    }
    let (ciphertext, tag) = encrypted.split_at(encrypted.len() - 16);
    Ok((
        BASE64.encode(salt),
        BASE64.encode(nonce_bytes),
        format!("{}:{}", BASE64.encode(ciphertext), BASE64.encode(tag)),
    ))
}

pub fn decrypt_secret(_salt: &str, nonce_b64: &str, ciphertext: &str) -> Result<String, String> {
    let key = encryption_key()?;
    let nonce: [u8; 12] = BASE64
        .decode(nonce_b64)
        .map_err(|_| "invalid nonce")?
        .try_into()
        .map_err(|_| "invalid nonce")?;
    if nonce.len() != 12 {
        return Err("invalid nonce".into());
    }
    let (cipher_b64, tag_b64) = ciphertext
        .split_once(':')
        .ok_or_else(|| "invalid ciphertext format".to_owned())?;
    let mut encrypted = BASE64
        .decode(cipher_b64)
        .map_err(|_| "invalid ciphertext")?;
    encrypted.extend(BASE64.decode(tag_b64).map_err(|_| "invalid auth tag")?);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "invalid encryption key")?;
    let plain = cipher
        .decrypt(&nonce.into(), encrypted.as_ref())
        .map_err(|_| "credential decryption failed")?;
    String::from_utf8(plain).map_err(|_| "credential is not utf-8".into())
}

#[derive(Clone)]
pub struct PgBrokerStore {
    pool: PgPool,
}

impl PgBrokerStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn load_credential(
        &self,
        broker: &str,
    ) -> Result<Option<RobinhoodCredential>, String> {
        let row = sqlx::query_as::<_, (String, String, String)>(
            "SELECT salt,nonce,ciphertext FROM broker_connections WHERE broker=$1",
        )
        .bind(broker)
        .fetch_optional(&self.pool)
        .await
        .map_err(|error| format!("broker credential load failed: {error}"))?;
        let Some((salt, nonce, ciphertext)) = row else {
            return Ok(None);
        };
        let json = decrypt_secret(&salt, &nonce, &ciphertext)?;
        serde_json::from_str(&json)
            .map(Some)
            .map_err(|error| format!("broker credential decode failed: {error}"))
    }

    pub async fn save_credential(
        &self,
        broker: &str,
        credential: &RobinhoodCredential,
    ) -> Result<(), String> {
        let json = serde_json::to_string(credential).map_err(|error| error.to_string())?;
        let (salt, nonce, ciphertext) = encrypt_secret(&json)?;
        let expires_at = DateTime::from_timestamp(credential.expires_at, 0);
        sqlx::query(
            r#"INSERT INTO broker_connections (broker,version,salt,nonce,ciphertext,client_id,expires_at,updated_at)
               VALUES ($1,'v1',$2,$3,$4,$5,$6,now())
               ON CONFLICT (broker) DO UPDATE SET version='v1',salt=$2,nonce=$3,ciphertext=$4,client_id=$5,expires_at=$6,updated_at=now()"#,
        )
        .bind(broker)
        .bind(salt)
        .bind(nonce)
        .bind(ciphertext)
        .bind(&credential.client_id)
        .bind(expires_at)
        .execute(&self.pool)
        .await
        .map_err(|error| format!("broker credential save failed: {error}"))?;
        Ok(())
    }

    pub async fn delete_credential(&self, broker: &str) -> Result<(), String> {
        sqlx::query("DELETE FROM broker_connections WHERE broker=$1")
            .bind(broker)
            .execute(&self.pool)
            .await
            .map_err(|error| format!("broker credential delete failed: {error}"))?;
        Ok(())
    }

    pub async fn save_order(&self, order: BrokerOrderRecord) -> Result<(), String> {
        sqlx::query(
            r#"INSERT INTO broker_orders
               (id,ref_id,signal_id,broker,underlying,option_type,strategy,quantity,limit_price,estimated_premium_usd,status,mode,thesis,request,response,error,created_at,updated_at)
               VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18)
               ON CONFLICT (ref_id) DO UPDATE SET status=$11,response=$15,error=$16,updated_at=$18"#,
        )
        .bind(order.id)
        .bind(order.ref_id)
        .bind(order.signal_id)
        .bind(order.broker)
        .bind(order.underlying)
        .bind(order.option_type)
        .bind(order.strategy)
        .bind(order.quantity as i32)
        .bind(order.limit_price)
        .bind(order.estimated_premium_usd)
        .bind(order.status)
        .bind(order.mode.as_str())
        .bind(order.thesis)
        .bind(order.request)
        .bind(order.response)
        .bind(order.error)
        .bind(order.created_at)
        .bind(order.updated_at)
        .execute(&self.pool)
        .await
        .map_err(|error| format!("broker order save failed: {error}"))?;
        Ok(())
    }

    pub async fn save_audit(&self, event: BrokerAuditEvent) -> Result<(), String> {
        sqlx::query(
            r#"INSERT INTO broker_audit_events (id,event_type,message,signal_id,order_id,details,created_at)
               VALUES ($1,$2,$3,$4,$5,$6,$7)"#,
        )
        .bind(event.id)
        .bind(event.event_type)
        .bind(event.message)
        .bind(event.signal_id)
        .bind(event.order_id)
        .bind(event.details)
        .bind(event.created_at)
        .execute(&self.pool)
        .await
        .map_err(|error| format!("broker audit save failed: {error}"))?;
        Ok(())
    }
}

impl PgBrokerStore {
    pub async fn load_recent_orders(&self, limit: i64) -> Result<Vec<BrokerOrderRecord>, String> {
        let rows = sqlx::query_as::<_, (serde_json::Value,)>(
            r#"SELECT jsonb_build_object(
              'id',id,'refId',ref_id,'signalId',signal_id,'broker',broker,'underlying',underlying,
              'optionType',option_type,'strategy',strategy,'quantity',quantity,'limitPrice',limit_price,
              'estimatedPremiumUsd',estimated_premium_usd,'status',status,'mode',mode,'thesis',thesis,
              'request',request,'response',response,'error',error,'createdAt',created_at,'updatedAt',updated_at
            ) FROM broker_orders ORDER BY created_at DESC LIMIT $1"#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| format!("broker order load failed: {error}"))?;
        rows.into_iter()
            .map(|(value,)| {
                serde_json::from_value(value)
                    .map_err(|error| format!("broker order decode failed: {error}"))
            })
            .collect()
    }

    pub async fn load_recent_audit(&self, limit: i64) -> Result<Vec<BrokerAuditEvent>, String> {
        let rows = sqlx::query_as::<_, (serde_json::Value,)>(
            r#"SELECT jsonb_build_object(
              'id',id,'eventType',event_type,'message',message,'signalId',signal_id,'orderId',order_id,
              'details',details,'createdAt',created_at
            ) FROM broker_audit_events ORDER BY created_at DESC LIMIT $1"#,
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .map_err(|error| format!("broker audit load failed: {error}"))?;
        rows.into_iter()
            .map(|(value,)| {
                serde_json::from_value(value)
                    .map_err(|error| format!("broker audit decode failed: {error}"))
            })
            .collect()
    }
}
