-- deploy/migrate.sql

-- 訊息表：最小可行，先不做 users/rooms（之後再補）
CREATE TABLE IF NOT EXISTS messages (
  id BIGSERIAL PRIMARY KEY,
  username TEXT NOT NULL,         -- 先用字串代表使用者
  body TEXT NOT NULL,
  approved BOOLEAN DEFAULT TRUE,  -- 是否通過審核
  moderation JSONB,               -- 審核細節（原因、規則）；JSONB 好查也彈性
  created_at TIMESTAMPTZ DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_messages_time ON messages(created_at DESC);

-- 投遞佇列（之後 mail-like delivery demo 用）
DO $$ BEGIN
  CREATE TYPE delivery_status AS ENUM('pending','delivering','done','failed');
EXCEPTION WHEN duplicate_object THEN null; END $$;

CREATE TABLE IF NOT EXISTS deliveries (
  id BIGSERIAL PRIMARY KEY,
  to_addr TEXT NOT NULL,
  subject TEXT,
  body TEXT NOT NULL,
  status delivery_status DEFAULT 'pending',
  retry INT DEFAULT 0,
  next_run_at TIMESTAMPTZ DEFAULT now(),
  last_error TEXT,
  created_at TIMESTAMPTZ DEFAULT now()
);
-- 工作者會用這個索引快速抓「到期可處理」的任務
CREATE INDEX IF NOT EXISTS idx_deliveries_sched ON deliveries(status, next_run_at);
