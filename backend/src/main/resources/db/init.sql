-- Users
CREATE TABLE IF NOT EXISTS users (
    id              BIGSERIAL PRIMARY KEY,
    username        VARCHAR(50)  NOT NULL UNIQUE,
    email           VARCHAR(255) NOT NULL UNIQUE,
    password_hash   VARCHAR(255) NOT NULL,
    display_name    VARCHAR(100),
    avatar_url      VARCHAR(500),
    bio             TEXT,
    role            VARCHAR(20)  NOT NULL DEFAULT 'USER',
    email_verified  BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Refresh tokens
CREATE TABLE IF NOT EXISTS refresh_tokens (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token_hash      VARCHAR(255) NOT NULL UNIQUE,
    expires_at      TIMESTAMPTZ  NOT NULL,
    revoked         BOOLEAN      NOT NULL DEFAULT FALSE,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Books
CREATE TABLE IF NOT EXISTS books (
    id              BIGSERIAL PRIMARY KEY,
    title           VARCHAR(500)  NOT NULL,
    title_reading   VARCHAR(500),
    cover_url       VARCHAR(1000),
    description     TEXT,
    isbn            VARCHAR(20),
    publisher       VARCHAR(200),
    language        VARCHAR(10)   NOT NULL DEFAULT 'ja',
    word_count      INTEGER,
    chapter_count   INTEGER,
    status          VARCHAR(20)   NOT NULL DEFAULT 'ONGOING',
    metadata        JSONB         NOT NULL DEFAULT '{}',
    average_rating  DECIMAL(3,2),
    rating_count    INTEGER       NOT NULL DEFAULT 0,
    view_count      BIGINT        NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW()
);

-- Tags
CREATE TABLE IF NOT EXISTS tags (
    id              SERIAL PRIMARY KEY,
    name            VARCHAR(50) NOT NULL UNIQUE,
    category        VARCHAR(30) NOT NULL,
    usage_count     INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS book_tags (
    book_id         BIGINT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    tag_id          INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (book_id, tag_id)
);

-- User library
CREATE TABLE IF NOT EXISTS user_library (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    book_id         BIGINT       NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    shelf           VARCHAR(20)  NOT NULL DEFAULT 'WANT_TO_READ',
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, book_id)
);

-- Reading progress
CREATE TABLE IF NOT EXISTS reading_progress (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    book_id         BIGINT       NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    chapter_index   INTEGER      NOT NULL,
    chapter_title   VARCHAR(500),
    cfi             VARCHAR(500),
    percentage      DECIMAL(5,2) NOT NULL,
    device_id       VARCHAR(100),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, book_id, device_id)
);

-- Reviews
CREATE TABLE IF NOT EXISTS reviews (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    book_id         BIGINT       NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    rating          DECIMAL(2,1) NOT NULL CHECK (rating >= 0.5 AND rating <= 5.0),
    title           VARCHAR(200),
    body            TEXT,
    spoiler_tags    JSONB        NOT NULL DEFAULT '[]',
    like_count      INTEGER      NOT NULL DEFAULT 0,
    comment_count   INTEGER      NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, book_id)
);

CREATE TABLE IF NOT EXISTS review_likes (
    review_id       BIGINT NOT NULL REFERENCES reviews(id) ON DELETE CASCADE,
    user_id         BIGINT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (review_id, user_id)
);

CREATE TABLE IF NOT EXISTS review_comments (
    id              BIGSERIAL PRIMARY KEY,
    review_id       BIGINT       NOT NULL REFERENCES reviews(id) ON DELETE CASCADE,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    body            TEXT         NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Forum
CREATE TABLE IF NOT EXISTS forum_categories (
    id              SERIAL PRIMARY KEY,
    name            VARCHAR(100) NOT NULL,
    slug            VARCHAR(100) NOT NULL UNIQUE,
    description     TEXT,
    sort_order      INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS forum_threads (
    id              BIGSERIAL PRIMARY KEY,
    category_id     INTEGER      NOT NULL REFERENCES forum_categories(id),
    user_id         BIGINT       NOT NULL REFERENCES users(id),
    title           VARCHAR(200) NOT NULL,
    body            TEXT         NOT NULL,
    is_pinned       BOOLEAN      NOT NULL DEFAULT FALSE,
    is_locked       BOOLEAN      NOT NULL DEFAULT FALSE,
    view_count      INTEGER      NOT NULL DEFAULT 0,
    reply_count     INTEGER      NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS forum_posts (
    id              BIGSERIAL PRIMARY KEY,
    thread_id       BIGINT       NOT NULL REFERENCES forum_threads(id) ON DELETE CASCADE,
    user_id         BIGINT       NOT NULL REFERENCES users(id),
    body            TEXT         NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

-- Sync log
CREATE TABLE IF NOT EXISTS sync_log (
    id              BIGSERIAL PRIMARY KEY,
    user_id         BIGINT       NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    entity_type     VARCHAR(50)  NOT NULL,
    entity_id       BIGINT       NOT NULL,
    operation       VARCHAR(10)  NOT NULL,
    payload         JSONB        NOT NULL,
    device_id       VARCHAR(100),
    synced_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sync_log_user_time ON sync_log (user_id, synced_at DESC);

-- Insert default forum categories
INSERT INTO forum_categories (name, slug, description, sort_order) VALUES
    ('综合讨论', 'general', '轻小说相关综合讨论', 1),
    ('书评推荐', 'recommendations', '推荐你喜欢的轻小说', 2),
    ('创作交流', 'creation', '同人创作与写作交流', 3),
    ('技术反馈', 'feedback', '网站/app功能建议与反馈', 4)
ON CONFLICT DO NOTHING;
