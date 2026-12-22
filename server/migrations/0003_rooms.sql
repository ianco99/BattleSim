CREATE TABLE rooms (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    owner_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    edition TEXT NOT NULL,
    invite_code TEXT NOT NULL UNIQUE,
    settings JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX rooms_by_owner ON rooms (owner_id);

CREATE TABLE room_members (
    room_id BIGINT NOT NULL REFERENCES rooms (id) ON DELETE CASCADE,
    user_id BIGINT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    role TEXT NOT NULL CHECK (role IN ('dungeon_master', 'player', 'spectator')),
    joined_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (room_id, user_id)
);

CREATE INDEX room_members_by_user ON room_members (user_id);

CREATE TABLE battles (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    room_id BIGINT NOT NULL REFERENCES rooms (id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX battles_by_room ON battles (room_id, id);

CREATE TABLE battle_events (
    battle_id BIGINT NOT NULL REFERENCES battles (id) ON DELETE CASCADE,
    event_index BIGINT NOT NULL,
    step_number BIGINT NOT NULL,
    is_concealed BOOLEAN NOT NULL,
    payload JSONB NOT NULL,
    PRIMARY KEY (battle_id, event_index)
);

CREATE TABLE room_strokes (
    room_id BIGINT NOT NULL REFERENCES rooms (id) ON DELETE CASCADE,
    stroke_id BIGINT NOT NULL,
    payload JSONB NOT NULL,
    PRIMARY KEY (room_id, stroke_id)
);

CREATE TABLE room_maps (
    room_id BIGINT PRIMARY KEY REFERENCES rooms (id) ON DELETE CASCADE,
    image_id TEXT NOT NULL UNIQUE,
    content_type TEXT NOT NULL,
    bytes BYTEA NOT NULL
);
