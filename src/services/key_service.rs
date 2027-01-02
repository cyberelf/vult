//! Key management service - API key CRUD operations
//!
//! This service provides high-level operations for managing API keys,
//! with automatic encryption and decryption.
//!
//! # Example
//!
//! ```rust,ignore
//! // Create a key
//! key_service.create("github", "token", "ghp_xxx...", None, None).await?;
//!
//! // List all keys (metadata only)
//! let keys = key_service.list().await?;
//!
//! // Get full key with decrypted value
//! let key = key_service.get("github", "token").await?;
//! println!("Value: {}", key.key_value);
//! ```

use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::crypto::EncryptedData;
use crate::database::VaultDb;
use crate::error::{Result, VaultError};

use super::{AuthService, CryptoService};

/// Complete API key with decrypted value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKey {
    /// Unique identifier
    pub id: String,
    /// Application name (e.g., "github", "aws")
    pub app_name: Option<String>,
    /// Key name (e.g., "token", "api-key")
    pub key_name: String,
    /// Decrypted key value
    pub key_value: String,
    /// Optional API URL
    pub api_url: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// API key metadata without the decrypted value.
///
/// Used for listing and searching to avoid decryption overhead.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyMetadata {
    /// Unique identifier
    pub id: String,
    /// Application name
    pub app_name: Option<String>,
    /// Key name
    pub key_name: String,
    /// Optional API URL
    pub api_url: Option<String>,
    /// Optional description
    pub description: Option<String>,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// Request to create a new API key.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateKeyRequest {
    /// Application name (optional)
    pub app_name: Option<String>,
    /// Key name (required)
    pub key_name: String,
    /// Key value (required)
    pub key_value: String,
    /// Optional API URL
    pub api_url: Option<String>,
    /// Optional description
    pub description: Option<String>,
}

/// Request to update an existing API key.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateKeyRequest {
    /// New app name (None = keep existing)
    pub app_name: Option<Option<String>>,
    /// New key name (None = keep existing)
    pub key_name: Option<String>,
    /// New key value (None = keep existing, Some = re-encrypt)
    pub key_value: Option<String>,
    /// New API URL (None = keep existing)
    pub api_url: Option<Option<String>>,
    /// New description (None = keep existing)
    pub description: Option<Option<String>>,
}

/// Key management service.
///
/// Provides CRUD operations for API keys with automatic encryption/decryption.
/// Requires the vault to be unlocked for all operations.
pub struct KeyService {
    db: Arc<VaultDb>,
    crypto: Arc<CryptoService>,
    auth: Arc<AuthService>,
}

fn key_write_error(error: sqlx::Error, app: Option<&str>, name: &str) -> VaultError {
    if error
        .as_database_error()
        .is_some_and(|db| db.is_unique_violation())
    {
        VaultError::duplicate_key(app.unwrap_or_default(), name)
    } else {
        VaultError::Database(error.to_string())
    }
}

impl KeyService {
    /// Creates a new key service.
    pub fn new(db: Arc<VaultDb>, crypto: Arc<CryptoService>, auth: Arc<AuthService>) -> Self {
        Self { db, crypto, auth }
    }

    /// Ensures the vault is unlocked before operations.
    async fn require_unlocked(&self) -> Result<()> {
        if !self.auth.is_unlocked_async().await {
            return Err(VaultError::Locked);
        }
        Ok(())
    }

    /// Creates a new API key.
    ///
    /// # Arguments
    ///
    /// * `app_name` - Application name (e.g., "github")
    /// * `key_name` - Key name (e.g., "token")
    /// * `key_value` - The secret key value
    /// * `api_url` - Optional API URL
    /// * `description` - Optional description
    ///
    /// # Returns
    ///
    /// The ID of the created key.
    ///
    /// # Errors
    ///
    /// - [`VaultError::Locked`] if vault is locked
    /// - [`VaultError::DuplicateKey`] if key already exists
    pub async fn create(
        &self,
        app_name: Option<&str>,
        key_name: &str,
        key_value: &str,
        api_url: Option<&str>,
        description: Option<&str>,
    ) -> Result<String> {
        let master_key = self.auth.write_session().await?;
        let app_name_str = app_name.unwrap_or("");

        // Encrypt with per-key encryption
        let (encrypted, salt) =
            self.crypto
                .encrypt_api_key(key_value, &master_key, app_name_str, key_name)?;

        // Generate ID
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().timestamp();

        // Insert into database
        sqlx::query(
            r#"
            INSERT INTO api_keys (id, app_name, key_name, api_url, description, 
                                  encrypted_key_value, nonce, key_salt, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
            "#,
        )
        .bind(&id)
        .bind(app_name)
        .bind(key_name)
        .bind(api_url)
        .bind(description)
        .bind(&encrypted.ciphertext)
        .bind(&encrypted.nonce)
        .bind(&salt[..])
        .bind(now)
        .bind(now)
        .execute(&self.db.pool)
        .await
        .map_err(|e| key_write_error(e, app_name, key_name))?;

        Ok(id)
    }

    /// Resolve a composite name for editing or deleting without retrieving a secret.
    pub async fn id_by_name(&self, app_name: &str, key_name: &str) -> Result<String> {
        self.require_unlocked().await?;
        sqlx::query_scalar(
            "SELECT id FROM api_keys
             WHERE (app_name = ?1 OR (app_name IS NULL AND ?1 = '')) AND key_name = ?2",
        )
        .bind(app_name)
        .bind(key_name)
        .fetch_optional(&self.db.pool)
        .await?
        .ok_or_else(|| VaultError::key_not_found(app_name, key_name))
    }

    /// Gets an API key with its decrypted value.
    ///
    /// # Arguments
    ///
    /// * `app_name` - Application name
    /// * `key_name` - Key name
    ///
    /// # Errors
    ///
    /// - [`VaultError::Locked`] if vault is locked
    /// - [`VaultError::NotFound`] if key doesn't exist
    pub async fn get(&self, app_name: &str, key_name: &str) -> Result<ApiKey> {
        self.require_unlocked().await?;

        let master_key = self.auth.get_vault_key().await?;

        // Query the key
        let row = sqlx::query(
            r#"
            SELECT id, app_name, key_name, api_url, description,
                   encrypted_key_value, nonce, key_salt, created_at, updated_at
            FROM api_keys
            WHERE (app_name = ?1 OR (app_name IS NULL AND ?1 = '')) AND key_name = ?2
            "#,
        )
        .bind(app_name)
        .bind(key_name)
        .fetch_optional(&self.db.pool)
        .await
        .map_err(|e| VaultError::Database(e.to_string()))?
        .ok_or_else(|| VaultError::key_not_found(app_name, key_name))?;

        // Extract fields
        let id: String = row.get("id");
        let db_app_name: Option<String> = row.get("app_name");
        let db_key_name: String = row.get("key_name");
        let api_url: Option<String> = row.get("api_url");
        let description: Option<String> = row.get("description");
        let encrypted_value: Vec<u8> = row.get("encrypted_key_value");
        let nonce: Vec<u8> = row.get("nonce");
        let key_salt: Vec<u8> = row.get("key_salt");
        let created_at: i64 = row.get("created_at");
        let updated_at: i64 = row.get("updated_at");

        // Decrypt the value
        let mut salt_array = [0u8; 32];
        if key_salt.len() == 32 {
            salt_array.copy_from_slice(&key_salt);
        }

        let encrypted = EncryptedData {
            ciphertext: encrypted_value,
            nonce,
        };

        let key_value = self.crypto.decrypt_api_key(
            &encrypted,
            &master_key,
            db_app_name.as_deref().unwrap_or(""),
            &db_key_name,
            &salt_array,
        )?;

        Ok(ApiKey {
            id,
            app_name: db_app_name,
            key_name: db_key_name,
            key_value,
            api_url,
            description,
            created_at: DateTime::from_timestamp(created_at, 0).unwrap_or_default(),
            updated_at: DateTime::from_timestamp(updated_at, 0).unwrap_or_default(),
        })
    }

    /// Gets an API key by ID with its decrypted value.
    pub async fn get_by_id(&self, id: &str) -> Result<ApiKey> {
        self.require_unlocked().await?;

        let master_key = self.auth.get_vault_key().await?;

        let row = sqlx::query(
            r#"
            SELECT id, app_name, key_name, api_url, description,
                   encrypted_key_value, nonce, key_salt, created_at, updated_at
            FROM api_keys
            WHERE id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db.pool)
        .await
        .map_err(|e| VaultError::Database(e.to_string()))?
        .ok_or_else(|| VaultError::NotFound(id.to_string()))?;

        // Extract and decrypt (same as get())
        let db_app_name: Option<String> = row.get("app_name");
        let db_key_name: String = row.get("key_name");
        let api_url: Option<String> = row.get("api_url");
        let description: Option<String> = row.get("description");
        let encrypted_value: Vec<u8> = row.get("encrypted_key_value");
        let nonce: Vec<u8> = row.get("nonce");
        let key_salt: Vec<u8> = row.get("key_salt");
        let created_at: i64 = row.get("created_at");
        let updated_at: i64 = row.get("updated_at");

        let mut salt_array = [0u8; 32];
        if key_salt.len() == 32 {
            salt_array.copy_from_slice(&key_salt);
        }

        let encrypted = EncryptedData {
            ciphertext: encrypted_value,
            nonce,
        };

        let key_value = self.crypto.decrypt_api_key(
            &encrypted,
            &master_key,
            db_app_name.as_deref().unwrap_or(""),
            &db_key_name,
            &salt_array,
        )?;

        Ok(ApiKey {
            id: id.to_string(),
            app_name: db_app_name,
            key_name: db_key_name,
            key_value,
            api_url,
            description,
            created_at: DateTime::from_timestamp(created_at, 0).unwrap_or_default(),
            updated_at: DateTime::from_timestamp(updated_at, 0).unwrap_or_default(),
        })
    }

    /// Lists all API keys (metadata only, no decryption).
    ///
    /// # Returns
    ///
    /// Vector of key metadata without decrypted values.
    pub async fn list(&self) -> Result<Vec<ApiKeyMetadata>> {
        self.require_unlocked().await?;

        let rows = sqlx::query(
            r#"
            SELECT id, app_name, key_name, api_url, description, created_at, updated_at
            FROM api_keys
            ORDER BY app_name, key_name
            "#,
        )
        .fetch_all(&self.db.pool)
        .await
        .map_err(|e| VaultError::Database(e.to_string()))?;

        let keys = rows
            .into_iter()
            .map(|row| ApiKeyMetadata {
                id: row.get("id"),
                app_name: row.get("app_name"),
                key_name: row.get("key_name"),
                api_url: row.get("api_url"),
                description: row.get("description"),
                created_at: DateTime::from_timestamp(row.get("created_at"), 0).unwrap_or_default(),
                updated_at: DateTime::from_timestamp(row.get("updated_at"), 0).unwrap_or_default(),
            })
            .collect();

        Ok(keys)
    }

    /// Searches for API keys matching a query.
    ///
    /// Searches in app_name, key_name, and description fields.
    /// Case-insensitive partial matching.
    pub async fn search(&self, query: &str) -> Result<Vec<ApiKeyMetadata>> {
        self.require_unlocked().await?;

        let pattern = format!("%{}%", query);

        let rows = sqlx::query(
            r#"
            SELECT id, app_name, key_name, api_url, description, created_at, updated_at
            FROM api_keys
            WHERE app_name LIKE ?1 OR key_name LIKE ?1 OR description LIKE ?1
            ORDER BY app_name, key_name
            "#,
        )
        .bind(&pattern)
        .fetch_all(&self.db.pool)
        .await
        .map_err(|e| VaultError::Database(e.to_string()))?;

        let keys = rows
            .into_iter()
            .map(|row| ApiKeyMetadata {
                id: row.get("id"),
                app_name: row.get("app_name"),
                key_name: row.get("key_name"),
                api_url: row.get("api_url"),
                description: row.get("description"),
                created_at: DateTime::from_timestamp(row.get("created_at"), 0).unwrap_or_default(),
                updated_at: DateTime::from_timestamp(row.get("updated_at"), 0).unwrap_or_default(),
            })
            .collect();

        Ok(keys)
    }

    /// Updates an existing API key.
    ///
    /// Only provided fields are updated. If `key_value` is provided,
    /// or if `app_name`/`key_name` changes, the key will be re-encrypted.
    pub async fn update(&self, id: &str, request: UpdateKeyRequest) -> Result<()> {
        let replacement = request.key_value.map(Zeroizing::new);
        let session = self.auth.write_session().await?;
        if replacement
            .as_ref()
            .is_some_and(|value| value.trim().is_empty())
        {
            return Err(VaultError::InvalidInput("API key cannot be blank".into()));
        }

        // Reserve the write before reading names. Concurrent edits must use the
        // committed encryption context, even when both edit different fields.
        let mut tx = self.db.pool.begin_with("BEGIN IMMEDIATE").await?;
        let row = sqlx::query(
            "SELECT app_name, key_name, api_url, description FROM api_keys WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| VaultError::NotFound(id.to_string()))?;
        let old_app: Option<String> = row.try_get("app_name")?;
        let old_name: String = row.try_get("key_name")?;
        let app = request.app_name.as_ref().unwrap_or(&old_app).as_deref();
        let name = request.key_name.as_deref().unwrap_or(&old_name);
        let url = request.api_url.unwrap_or(row.try_get("api_url")?);
        let description = request.description.unwrap_or(row.try_get("description")?);
        let renamed = app != old_app.as_deref() || name != old_name;
        let now = Utc::now().timestamp();

        if replacement.is_some() || renamed {
            let (encrypted, salt) = {
                let value = match replacement {
                    Some(value) => value,
                    None => {
                        let (ciphertext, nonce, salt): (Vec<u8>, Vec<u8>, Vec<u8>) =
                            sqlx::query_as("SELECT encrypted_key_value, nonce, key_salt FROM api_keys WHERE id = ?")
                                .bind(id)
                                .fetch_one(&mut *tx)
                                .await?;
                        let salt = salt.as_slice().try_into().map_err(|_| {
                            VaultError::Decryption("Invalid key salt length".into())
                        })?;
                        Zeroizing::new(self.crypto.decrypt_api_key(
                            &EncryptedData { ciphertext, nonce },
                            &session,
                            old_app.as_deref().unwrap_or_default(),
                            &old_name,
                            salt,
                        )?)
                    }
                };
                self.crypto
                    .encrypt_api_key(&value, &session, app.unwrap_or_default(), name)?
            }; // Drop the temporary plaintext before the SQL write, including on error.

            sqlx::query(
                "UPDATE api_keys SET app_name = ?, key_name = ?, api_url = ?, description = ?,
                 encrypted_key_value = ?, nonce = ?, key_salt = ?, updated_at = ? WHERE id = ?",
            )
            .bind(app)
            .bind(name)
            .bind(&url)
            .bind(&description)
            .bind(&encrypted.ciphertext)
            .bind(&encrypted.nonce)
            .bind(&salt[..])
            .bind(now)
            .bind(id)
            .execute(&mut *tx)
            .await
            .map_err(|e| key_write_error(e, app, name))?;
        } else {
            sqlx::query(
                "UPDATE api_keys SET api_url = ?, description = ?, updated_at = ? WHERE id = ?",
            )
            .bind(&url)
            .bind(&description)
            .bind(now)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    /// Deletes an API key.
    ///
    /// # Returns
    ///
    /// The metadata of the deleted key for confirmation.
    pub async fn delete(&self, id: &str) -> Result<ApiKeyMetadata> {
        let _session = self.auth.write_session().await?;

        // First get the key metadata
        let row = sqlx::query(
            r#"
            SELECT id, app_name, key_name, api_url, description, created_at, updated_at
            FROM api_keys
            WHERE id = ?1
            "#,
        )
        .bind(id)
        .fetch_optional(&self.db.pool)
        .await
        .map_err(|e| VaultError::Database(e.to_string()))?
        .ok_or_else(|| VaultError::NotFound(id.to_string()))?;

        let metadata = ApiKeyMetadata {
            id: row.get("id"),
            app_name: row.get("app_name"),
            key_name: row.get("key_name"),
            api_url: row.get("api_url"),
            description: row.get("description"),
            created_at: DateTime::from_timestamp(row.get("created_at"), 0).unwrap_or_default(),
            updated_at: DateTime::from_timestamp(row.get("updated_at"), 0).unwrap_or_default(),
        };

        // Delete the key
        sqlx::query("DELETE FROM api_keys WHERE id = ?1")
            .bind(id)
            .execute(&self.db.pool)
            .await
            .map_err(|e| VaultError::Database(e.to_string()))?;

        Ok(metadata)
    }

    /// Deletes an API key by app_name and key_name.
    pub async fn delete_by_name(&self, app_name: &str, key_name: &str) -> Result<ApiKeyMetadata> {
        let id = self.id_by_name(app_name, key_name).await?;
        self.delete(&id).await
    }

    /// Counts total number of API keys.
    pub async fn count(&self) -> Result<i64> {
        self.require_unlocked().await?;

        let row = sqlx::query("SELECT COUNT(*) as count FROM api_keys")
            .fetch_one(&self.db.pool)
            .await
            .map_err(|e| VaultError::Database(e.to_string()))?;

        Ok(row.get("count"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to create fully configured test services
    async fn setup_test_services() -> (KeyService, Arc<AuthService>) {
        let db = Arc::new(VaultDb::new("sqlite::memory:").await.unwrap());
        let crypto = Arc::new(CryptoService::new());
        let auth = Arc::new(AuthService::new(Arc::clone(&db), Arc::clone(&crypto)));

        // Initialize vault
        auth.init_vault("test-pin-123").await.unwrap();

        let key_service = KeyService::new(Arc::clone(&db), Arc::clone(&crypto), Arc::clone(&auth));

        (key_service, auth)
    }

    #[tokio::test]
    async fn test_create_key() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "ghp_test123", None, None)
            .await
            .unwrap();

        assert!(!id.is_empty());
        // ID should be a valid UUID
        assert!(Uuid::parse_str(&id).is_ok());
    }

    #[tokio::test]
    async fn test_create_and_get_key() {
        let (service, _auth) = setup_test_services().await;

        service
            .create(
                Some("github"),
                "token",
                "ghp_secret_value",
                Some("https://api.github.com"),
                Some("My GitHub token"),
            )
            .await
            .unwrap();

        let key = service.get("github", "token").await.unwrap();

        assert_eq!(key.app_name, Some("github".to_string()));
        assert_eq!(key.key_name, "token");
        assert_eq!(key.key_value, "ghp_secret_value");
        assert_eq!(key.api_url, Some("https://api.github.com".to_string()));
        assert_eq!(key.description, Some("My GitHub token".to_string()));
    }

    #[tokio::test]
    async fn test_create_key_without_app_name() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(None, "standalone-key", "secret123", None, None)
            .await
            .unwrap();

        assert!(!id.is_empty());

        let key = service.get_by_id(&id).await.unwrap();
        assert!(key.app_name.is_none());
        assert_eq!(key.key_name, "standalone-key");
    }

    #[tokio::test]
    async fn test_duplicate_key_error() {
        let (service, _auth) = setup_test_services().await;

        service
            .create(Some("github"), "token", "value1", None, None)
            .await
            .unwrap();

        let result = service
            .create(Some("github"), "token", "value2", None, None)
            .await;

        assert!(matches!(result, Err(VaultError::DuplicateKey { .. })));
    }

    #[tokio::test]
    async fn names_are_scoped_to_the_app_on_create_and_update() {
        let (service, _auth) = setup_test_services().await;
        service
            .create(Some("alpha"), "token", "one", None, None)
            .await
            .unwrap();
        service
            .create(Some("alpha"), "other", "two", None, None)
            .await
            .unwrap();
        let id = service
            .create(Some("beta"), "token", "three", None, None)
            .await
            .unwrap();
        let conflict = service
            .update(
                &id,
                UpdateKeyRequest {
                    app_name: Some(Some("alpha".into())),
                    ..Default::default()
                },
            )
            .await;
        assert!(
            matches!(conflict, Err(VaultError::DuplicateKey { app_name, key_name })
            if app_name == "alpha" && key_name == "token")
        );
        assert_eq!(
            service.get("alpha", "token").await.unwrap().key_value,
            "one"
        );
        assert_eq!(
            service.get("beta", "token").await.unwrap().key_value,
            "three"
        );
        service
            .update(
                &id,
                UpdateKeyRequest {
                    key_name: Some("other".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(
            service.get("beta", "other").await.unwrap().key_value,
            "three"
        );
    }

    #[tokio::test]
    async fn omitted_and_empty_app_names_share_one_scope() {
        let (service, _auth) = setup_test_services().await;
        service
            .create(None, "token", "one", None, None)
            .await
            .unwrap();
        for app in [None, Some("")] {
            let result = service.create(app, "token", "two", None, None).await;
            assert!(matches!(result, Err(VaultError::DuplicateKey { .. })));
        }
        service
            .create(Some("alpha"), "token", "three", None, None)
            .await
            .unwrap();
        assert_eq!(service.get("", "token").await.unwrap().key_value, "one");
    }

    #[tokio::test]
    async fn test_list_keys() {
        let (service, _auth) = setup_test_services().await;

        service
            .create(Some("github"), "token", "v1", None, None)
            .await
            .unwrap();
        service
            .create(Some("aws"), "secret", "v2", None, None)
            .await
            .unwrap();
        service
            .create(None, "standalone", "v3", None, None)
            .await
            .unwrap();

        let keys = service.list().await.unwrap();

        assert_eq!(keys.len(), 3);
    }

    #[tokio::test]
    async fn test_list_empty() {
        let (service, _auth) = setup_test_services().await;

        let keys = service.list().await.unwrap();
        assert!(keys.is_empty());
    }

    #[tokio::test]
    async fn test_search_keys() {
        let (service, _auth) = setup_test_services().await;

        service
            .create(
                Some("github"),
                "personal",
                "v1",
                None,
                Some("Personal access token"),
            )
            .await
            .unwrap();
        service
            .create(Some("github"), "work", "v2", None, Some("Work token"))
            .await
            .unwrap();
        service
            .create(Some("aws"), "secret", "v3", None, None)
            .await
            .unwrap();

        let results = service.search("github").await.unwrap();
        assert_eq!(results.len(), 2);

        let results = service.search("personal").await.unwrap();
        assert_eq!(results.len(), 1);

        let results = service.search("token").await.unwrap();
        assert_eq!(results.len(), 2); // matches description "token"
    }

    #[tokio::test]
    async fn test_delete_key() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "secret", None, None)
            .await
            .unwrap();

        assert!(service.get_by_id(&id).await.is_ok());

        service.delete(&id).await.unwrap();

        let result = service.get_by_id(&id).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_delete_by_name() {
        let (service, _auth) = setup_test_services().await;

        service
            .create(Some("github"), "token", "secret", None, None)
            .await
            .unwrap();

        service.delete_by_name("github", "token").await.unwrap();

        let result = service.get("github", "token").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_update_key_value() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "old_value", None, None)
            .await
            .unwrap();

        let update = UpdateKeyRequest {
            key_value: Some("new_value".to_string()),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        let key = service.get_by_id(&id).await.unwrap();
        assert_eq!(key.key_value, "new_value");
    }

    #[tokio::test]
    async fn test_count() {
        let (service, _auth) = setup_test_services().await;

        assert_eq!(service.count().await.unwrap(), 0);

        service
            .create(Some("a"), "k1", "v1", None, None)
            .await
            .unwrap();
        assert_eq!(service.count().await.unwrap(), 1);

        service
            .create(Some("b"), "k2", "v2", None, None)
            .await
            .unwrap();
        assert_eq!(service.count().await.unwrap(), 2);
    }

    #[tokio::test]
    async fn test_operations_require_unlocked() {
        let (service, auth) = setup_test_services().await;

        // Create a key while unlocked
        service
            .create(Some("github"), "token", "secret", None, None)
            .await
            .unwrap();

        // Lock the vault
        auth.lock().await.unwrap();

        // All operations should fail
        let result = service.create(Some("new"), "key", "v", None, None).await;
        assert!(result.is_err());

        let result = service.list().await;
        assert!(result.is_err());

        let result = service.get("github", "token").await;
        assert!(result.is_err());
    }

    // Test re-encryption when app_name changes
    #[tokio::test]
    async fn test_update_key_with_app_name_change() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "ghp_secret123", None, None)
            .await
            .unwrap();

        // Get the original key to verify value remains the same
        let original_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(original_key.app_name, Some("github".to_string()));
        assert_eq!(original_key.key_name, "token");
        assert_eq!(original_key.key_value, "ghp_secret123");

        // Update app_name from "github" to "gitlab"
        let update = UpdateKeyRequest {
            app_name: Some(Some("gitlab".to_string())),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("gitlab".to_string()));
        assert_eq!(updated_key.key_name, "token");
        assert_eq!(updated_key.key_value, "ghp_secret123"); // Value should remain the same

        // Verify the key can be accessed with new app_name
        let key_by_name = service.get("gitlab", "token").await.unwrap();
        assert_eq!(key_by_name.key_value, "ghp_secret123");

        // Verify old app_name no longer works
        let result = service.get("github", "token").await;
        assert!(result.is_err());
    }

    // Test re-encryption when key_name changes
    #[tokio::test]
    async fn test_update_key_with_key_name_change() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "ghp_secret123", None, None)
            .await
            .unwrap();

        // Get the original key
        let original_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(original_key.app_name, Some("github".to_string()));
        assert_eq!(original_key.key_name, "token");
        assert_eq!(original_key.key_value, "ghp_secret123");

        // Update key_name from "token" to "access-token"
        let update = UpdateKeyRequest {
            key_name: Some("access-token".to_string()),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("github".to_string()));
        assert_eq!(updated_key.key_name, "access-token");
        assert_eq!(updated_key.key_value, "ghp_secret123");

        // Verify the key can be accessed with new key_name
        let key_by_name = service.get("github", "access-token").await.unwrap();
        assert_eq!(key_by_name.key_value, "ghp_secret123");

        // Verify old key_name no longer works
        let result = service.get("github", "token").await;
        assert!(result.is_err());
    }

    // Test re-encryption when both app_name and key_name change
    #[tokio::test]
    async fn test_update_key_with_both_name_changes() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "ghp_secret123", None, None)
            .await
            .unwrap();

        // Get the original key
        let original_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(original_key.app_name, Some("github".to_string()));
        assert_eq!(original_key.key_name, "token");
        assert_eq!(original_key.key_value, "ghp_secret123");

        // Update both app_name and key_name
        let update = UpdateKeyRequest {
            app_name: Some(Some("gitlab".to_string())),
            key_name: Some("access-token".to_string()),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("gitlab".to_string()));
        assert_eq!(updated_key.key_name, "access-token");
        assert_eq!(updated_key.key_value, "ghp_secret123");

        // Verify the key can be accessed with new names
        let key_by_name = service.get("gitlab", "access-token").await.unwrap();
        assert_eq!(key_by_name.key_value, "ghp_secret123");

        // Verify old names no longer work
        let result1 = service.get("github", "token").await;
        assert!(result1.is_err());

        let result2 = service.get("github", "access-token").await;
        assert!(result2.is_err());

        let result3 = service.get("gitlab", "token").await;
        assert!(result3.is_err());
    }

    // Test re-encryption when key_value changes with app_name
    #[tokio::test]
    async fn test_update_key_value_with_app_name_change() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "old_secret", None, None)
            .await
            .unwrap();

        // Update both key_value and app_name
        let update = UpdateKeyRequest {
            app_name: Some(Some("gitlab".to_string())),
            key_value: Some("new_secret".to_string()),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("gitlab".to_string()));
        assert_eq!(updated_key.key_name, "token");
        assert_eq!(updated_key.key_value, "new_secret");

        // Verify the key can be accessed with new app_name and has new value
        let key_by_name = service.get("gitlab", "token").await.unwrap();
        assert_eq!(key_by_name.key_value, "new_secret");
    }

    // Test update with empty app_name change
    #[tokio::test]
    async fn test_update_key_with_app_name_to_none() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(Some("github"), "token", "secret123", None, None)
            .await
            .unwrap();

        // Change app_name from Some("github") to None
        let update = UpdateKeyRequest {
            app_name: Some(None), // This sets app_name to NULL
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert!(updated_key.app_name.is_none());
        assert_eq!(updated_key.key_name, "token");
        assert_eq!(updated_key.key_value, "secret123");

        // Verify the key can be accessed with no app_name
        let key_by_name = service.get("", "token").await.unwrap();
        assert_eq!(key_by_name.key_value, "secret123");
    }

    // Test update from no app_name to app_name
    #[tokio::test]
    async fn test_update_key_from_no_app_name_to_app_name() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(None, "token", "secret123", None, None)
            .await
            .unwrap();

        // Change app_name from None to Some("gitlab")
        let update = UpdateKeyRequest {
            app_name: Some(Some("gitlab".to_string())),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify the update worked
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("gitlab".to_string()));
        assert_eq!(updated_key.key_name, "token");
        assert_eq!(updated_key.key_value, "secret123");

        // Verify the key can be accessed with new app_name
        let key_by_name = service.get("gitlab", "token").await.unwrap();
        assert_eq!(key_by_name.key_value, "secret123");

        // Verify old access method no longer works
        let result = service.get("", "token").await;
        assert!(result.is_err());
    }

    // Test error handling when updating non-existent key
    #[tokio::test]
    async fn test_update_non_existent_key() {
        let (service, _auth) = setup_test_services().await;

        let update = UpdateKeyRequest {
            key_name: Some("new-name".to_string()),
            ..Default::default()
        };

        let result = service.update("non-existent-id", update).await;
        assert!(result.is_err());
    }

    async fn payload(service: &KeyService, id: &str) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        sqlx::query_as("SELECT encrypted_key_value, nonce, key_salt FROM api_keys WHERE id = ?")
            .bind(id)
            .fetch_one(&service.db.pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn only_rename_without_replacement_requires_a_readable_secret() {
        let (service, _) = setup_test_services().await;
        let id = service
            .create(Some("old"), "token", "original", None, None)
            .await
            .unwrap();
        sqlx::query("UPDATE api_keys SET encrypted_key_value = X'00' WHERE id = ?")
            .bind(&id)
            .execute(&service.db.pool)
            .await
            .unwrap();
        let before = payload(&service, &id).await;
        assert_eq!(service.id_by_name("old", "token").await.unwrap(), id);
        let metadata = UpdateKeyRequest {
            app_name: Some(Some("old".into())),
            key_name: Some("token".into()),
            description: Some(Some("edited".into())),
            api_url: Some(Some("https://example.org".into())),
            ..Default::default()
        };
        service.update(&id, metadata).await.unwrap();
        assert_eq!(payload(&service, &id).await, before);
        let mut rename = UpdateKeyRequest {
            app_name: Some(Some("new".into())),
            description: Some(None),
            ..Default::default()
        };
        assert!(matches!(
            service.update(&id, rename.clone()).await,
            Err(VaultError::Decryption(_))
        ));
        let row = service.list().await.unwrap().remove(0);
        assert_eq!(row.app_name.as_deref(), Some("old"));
        assert_eq!(row.description.as_deref(), Some("edited"));
        assert_eq!(payload(&service, &id).await, before);
        rename.key_value = Some("replacement".into());
        service.update(&id, rename).await.unwrap();
        let saved = service.get("new", "token").await.unwrap();
        assert_eq!(saved.key_value, "replacement");
        assert!(saved.description.is_none());
        assert_eq!(saved.api_url.as_deref(), Some("https://example.org"));
    }

    #[tokio::test]
    async fn lock_waits_for_an_admitted_edit_and_denies_later_writes() {
        let (service, auth) = setup_test_services().await;
        let id = service
            .create(None, "token", "original", None, None)
            .await
            .unwrap();
        // Occupy the pool so a real update pauses after admission, before SQL.
        let mut held = Vec::new();
        for _ in 0..service.db.pool.options().get_max_connections() {
            held.push(service.db.pool.acquire().await.unwrap());
        }
        let edit = service.update(
            &id,
            UpdateKeyRequest {
                description: Some(Some("admitted".into())),
                ..Default::default()
            },
        );
        tokio::pin!(edit);
        tokio::select! {
            biased;
            _ = &mut edit => panic!("edit completed without a database connection"),
            _ = std::future::ready(()) => {}
        }
        let lock = auth.lock();
        tokio::pin!(lock);
        tokio::select! {
            biased;
            _ = &mut lock => panic!("lock bypassed an admitted edit"),
            _ = std::future::ready(()) => {}
        }
        let request = UpdateKeyRequest {
            key_value: Some("changed".into()),
            ..Default::default()
        };
        let later = service.update(&id, request);
        tokio::pin!(later);
        tokio::select! {
            biased;
            _ = &mut later => panic!("edit bypassed a waiting lock"),
            _ = std::future::ready(()) => {}
        }
        drop(held);
        edit.await.unwrap();
        lock.await.unwrap();
        assert!(matches!(later.await, Err(VaultError::Locked)));
        auth.unlock("test-pin-123").await.unwrap();
        let saved = service.get_by_id(&id).await.unwrap();
        assert_eq!(saved.key_value, "original");
        assert_eq!(saved.description.as_deref(), Some("admitted"));
    }

    #[tokio::test]
    async fn pin_rotation_rolls_back_all_rows_on_a_late_failure() {
        let (service, auth) = setup_test_services().await;
        let id = service
            .create(None, "token", "original", None, None)
            .await
            .unwrap();
        let before = payload(&service, &id).await;
        sqlx::query(
            "CREATE TRIGGER reject_change BEFORE UPDATE ON vault_config
                     BEGIN SELECT RAISE(ABORT, 'test abort'); END",
        )
        .execute(&service.db.pool)
        .await
        .unwrap();
        assert!(auth
            .change_pin("test-pin-123", "changed-pin")
            .await
            .is_err());
        assert_eq!(payload(&service, &id).await, before);
        sqlx::query("DROP TRIGGER reject_change")
            .execute(&service.db.pool)
            .await
            .unwrap();
        auth.change_pin("test-pin-123", "changed-pin")
            .await
            .unwrap();
        auth.lock().await.unwrap();
        auth.unlock("changed-pin").await.unwrap();
        assert_eq!(service.get_by_id(&id).await.unwrap().key_value, "original");
    }

    // Test partial update - only description
    #[tokio::test]
    async fn test_update_key_metadata_only() {
        let (service, _auth) = setup_test_services().await;

        let id = service
            .create(
                Some("github"),
                "token",
                "secret123",
                None,
                Some("Old description"),
            )
            .await
            .unwrap();

        // Update only description
        let update = UpdateKeyRequest {
            description: Some(Some("New description".to_string())),
            ..Default::default()
        };

        service.update(&id, update).await.unwrap();

        // Verify only description changed
        let updated_key = service.get_by_id(&id).await.unwrap();
        assert_eq!(updated_key.app_name, Some("github".to_string()));
        assert_eq!(updated_key.key_name, "token");
        assert_eq!(updated_key.key_value, "secret123");
        assert_eq!(updated_key.description, Some("New description".to_string()));
    }
}
