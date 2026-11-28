/// PostgreSQL DDL translation of the upstream Prisma schema. Table and column
/// names intentionally match Prisma's wire/database names so existing data can
/// be reused without a conceptual migration.
pub const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS users (
  id TEXT PRIMARY KEY,
  email TEXT NOT NULL,
  name TEXT NOT NULL,
  "hashedPassword" TEXT NOT NULL,
  role TEXT NOT NULL DEFAULT 'user',
  "sessionVersion" INTEGER NOT NULL DEFAULT 0,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE(email)
);
CREATE TABLE IF NOT EXISTS "user" (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  email TEXT NOT NULL UNIQUE,
  "emailVerified" BOOLEAN NOT NULL DEFAULT FALSE,
  image TEXT,
  role TEXT NOT NULL DEFAULT 'user',
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE "user" ADD COLUMN IF NOT EXISTS banned BOOLEAN NOT NULL DEFAULT FALSE;
ALTER TABLE "user" ADD COLUMN IF NOT EXISTS "banReason" TEXT;
ALTER TABLE "user" ADD COLUMN IF NOT EXISTS "banExpires" TIMESTAMPTZ;
CREATE TABLE IF NOT EXISTS session (
  id TEXT PRIMARY KEY,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  token TEXT NOT NULL UNIQUE,
  "expiresAt" TIMESTAMPTZ NOT NULL,
  "ipAddress" TEXT,
  "userAgent" TEXT,
  "activeOrganizationId" TEXT,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE session ADD COLUMN IF NOT EXISTS "impersonatedBy" TEXT;
CREATE INDEX IF NOT EXISTS session_token_idx ON session(token);
CREATE INDEX IF NOT EXISTS session_user_idx ON session("userId");
CREATE TABLE IF NOT EXISTS account (
  id TEXT PRIMARY KEY,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  "accountId" TEXT NOT NULL,
  "providerId" TEXT NOT NULL,
  "accessToken" TEXT,
  "refreshToken" TEXT,
  "accessTokenExpiresAt" TIMESTAMPTZ,
  "refreshTokenExpiresAt" TIMESTAMPTZ,
  scope TEXT,
  "idToken" TEXT,
  password TEXT,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE("providerId", "accountId")
);
CREATE TABLE IF NOT EXISTS verification (
  id TEXT PRIMARY KEY,
  identifier TEXT NOT NULL,
  value TEXT NOT NULL,
  "expiresAt" TIMESTAMPTZ NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS verification_identifier_idx ON verification(identifier);
CREATE TABLE IF NOT EXISTS favorites (
  id TEXT PRIMARY KEY,
  "tenantId" TEXT,
  "entityId" TEXT NOT NULL,
  "pluginId" TEXT NOT NULL,
  label TEXT NOT NULL,
  "pluginName" TEXT NOT NULL,
  "lastSeen" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  notes TEXT,
  UNIQUE("userId", "entityId")
);
CREATE INDEX IF NOT EXISTS favorites_tenant_idx ON favorites("tenantId");
CREATE TABLE IF NOT EXISTS installed_plugins (
  id TEXT PRIMARY KEY,
  "tenantId" TEXT,
  "pluginId" TEXT NOT NULL,
  version TEXT NOT NULL,
  config TEXT NOT NULL DEFAULT '{}',
  enabled BOOLEAN NOT NULL DEFAULT TRUE,
  "installedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE("tenantId", "pluginId")
);
CREATE INDEX IF NOT EXISTS installed_plugins_tenant_idx ON installed_plugins("tenantId");
CREATE TABLE IF NOT EXISTS settings (
  id TEXT PRIMARY KEY,
  "tenantId" TEXT,
  key TEXT NOT NULL,
  value TEXT NOT NULL,
  UNIQUE("tenantId", key)
);
CREATE INDEX IF NOT EXISTS settings_tenant_idx ON settings("tenantId");
CREATE TABLE IF NOT EXISTS workspaces (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  subdomain TEXT NOT NULL UNIQUE,
  "ownerId" TEXT,
  status TEXT NOT NULL DEFAULT 'trialing',
  plan TEXT NOT NULL DEFAULT 'basic',
  tier TEXT NOT NULL DEFAULT 'free',
  locked BOOLEAN NOT NULL DEFAULT FALSE,
  "lockedReason" TEXT,
  "lockedAt" TIMESTAMPTZ,
  "tierStampedAt" TIMESTAMPTZ,
  "trialEndsAt" TIMESTAMPTZ,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS workspace_members (
  id TEXT PRIMARY KEY,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  "workspaceId" TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  role TEXT NOT NULL DEFAULT 'member',
  "joinedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE("userId", "workspaceId")
);
CREATE TABLE IF NOT EXISTS marketplace_credentials (
  id TEXT PRIMARY KEY,
  "tenantId" TEXT,
  version TEXT NOT NULL,
  salt TEXT NOT NULL,
  nonce TEXT NOT NULL,
  ciphertext TEXT NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE("tenantId")
);
CREATE TABLE IF NOT EXISTS user_api_keys (
  id TEXT PRIMARY KEY,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  "tenantId" TEXT,
  prefix TEXT NOT NULL UNIQUE,
  "hashedSecret" TEXT NOT NULL,
  name TEXT NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "lastUsedAt" TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS user_api_keys_tenant_idx ON user_api_keys("tenantId");
CREATE TABLE IF NOT EXISTS organization (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  slug TEXT NOT NULL UNIQUE,
  logo TEXT,
  metadata TEXT,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS org_tiers (
  id TEXT PRIMARY KEY,
  "organizationId" TEXT NOT NULL UNIQUE REFERENCES organization(id) ON DELETE CASCADE,
  tier TEXT NOT NULL DEFAULT 'free',
  status TEXT NOT NULL DEFAULT 'active',
  "trialEndsAt" TIMESTAMPTZ,
  "periodEndsAt" TIMESTAMPTZ,
  "pendingLockAt" TIMESTAMPTZ,
  "pendingLockReason" TEXT,
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS member (
  id TEXT PRIMARY KEY,
  "organizationId" TEXT NOT NULL,
  "userId" TEXT NOT NULL,
  role TEXT NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE("organizationId", "userId")
);
CREATE TABLE IF NOT EXISTS invitation (
  id TEXT PRIMARY KEY,
  "organizationId" TEXT NOT NULL,
  email TEXT NOT NULL,
  role TEXT NOT NULL,
  status TEXT NOT NULL,
  "expiresAt" TIMESTAMPTZ NOT NULL,
  "inviterId" TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS "apiKey" (
  id TEXT PRIMARY KEY,
  "userId" TEXT,
  "organizationId" TEXT,
  name TEXT,
  key TEXT NOT NULL UNIQUE,
  prefix TEXT,
  metadata TEXT,
  "expiresAt" TIMESTAMPTZ,
  remaining INTEGER,
  "refillAmount" INTEGER,
  "refillInterval" INTEGER,
  "rateLimitEnabled" BOOLEAN NOT NULL DEFAULT FALSE,
  "rateLimitTimeWindow" INTEGER,
  "rateLimitMax" INTEGER,
  permissions TEXT,
  enabled BOOLEAN NOT NULL DEFAULT TRUE,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "lastUsedAt" TIMESTAMPTZ
);
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS "configId" TEXT NOT NULL DEFAULT 'default';
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS start TEXT;
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS "referenceId" TEXT;
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS "lastRefillAt" TIMESTAMPTZ;
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS "lastRequest" TIMESTAMPTZ;
ALTER TABLE "apiKey" ADD COLUMN IF NOT EXISTS "requestCount" INTEGER NOT NULL DEFAULT 0;
UPDATE "apiKey" SET "referenceId"=COALESCE("userId","organizationId") WHERE "referenceId" IS NULL;
CREATE INDEX IF NOT EXISTS apikey_reference_idx ON "apiKey"("referenceId");
CREATE TABLE IF NOT EXISTS jwks (
  id TEXT PRIMARY KEY,
  "publicKey" TEXT NOT NULL,
  "privateKey" TEXT NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "expiresAt" TIMESTAMPTZ
);
CREATE TABLE IF NOT EXISTS setup_tokens (
  id TEXT PRIMARY KEY,
  "tokenHash" TEXT NOT NULL UNIQUE,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  "organizationId" TEXT,
  "expiresAt" TIMESTAMPTZ NOT NULL,
  "usedAt" TIMESTAMPTZ,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS broker_connections (
  broker TEXT PRIMARY KEY,
  version TEXT NOT NULL,
  salt TEXT NOT NULL,
  nonce TEXT NOT NULL,
  ciphertext TEXT NOT NULL,
  client_id TEXT NOT NULL,
  expires_at TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS broker_orders (
  id TEXT PRIMARY KEY,
  ref_id TEXT NOT NULL UNIQUE,
  signal_id TEXT NOT NULL,
  broker TEXT NOT NULL,
  underlying TEXT NOT NULL,
  option_type TEXT NOT NULL,
  strategy TEXT NOT NULL,
  quantity INTEGER NOT NULL,
  limit_price DOUBLE PRECISION,
  estimated_premium_usd DOUBLE PRECISION NOT NULL,
  status TEXT NOT NULL,
  mode TEXT NOT NULL,
  thesis TEXT NOT NULL,
  request JSONB NOT NULL,
  response JSONB NOT NULL,
  error TEXT,
  created_at TIMESTAMPTZ NOT NULL,
  updated_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS broker_orders_signal_idx ON broker_orders(signal_id);
CREATE INDEX IF NOT EXISTS broker_orders_created_idx ON broker_orders(created_at);
CREATE TABLE IF NOT EXISTS broker_audit_events (
  id TEXT PRIMARY KEY,
  event_type TEXT NOT NULL,
  message TEXT NOT NULL,
  signal_id TEXT,
  order_id TEXT,
  details JSONB NOT NULL,
  created_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX IF NOT EXISTS broker_audit_created_idx ON broker_audit_events(created_at);
CREATE TABLE IF NOT EXISTS alert_rules (
  id TEXT PRIMARY KEY,
  "userId" TEXT NOT NULL REFERENCES "user"(id) ON DELETE CASCADE,
  "pluginId" TEXT NOT NULL,
  name TEXT NOT NULL,
  condition JSONB NOT NULL,
  enabled BOOLEAN NOT NULL DEFAULT TRUE,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now(),
  "updatedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS alert_events (
  id TEXT PRIMARY KEY,
  "ruleId" TEXT NOT NULL REFERENCES alert_rules(id) ON DELETE CASCADE,
  "pluginId" TEXT NOT NULL,
  "entityId" TEXT,
  summary TEXT NOT NULL,
  "matchedAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS cross_service_nonces (
  id TEXT PRIMARY KEY,
  nonce TEXT NOT NULL UNIQUE,
  "expiresAt" TIMESTAMPTZ NOT NULL,
  "createdAt" TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS cross_service_nonces_expiry_idx ON cross_service_nonces("expiresAt");
"#;
