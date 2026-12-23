CREATE TABLE room_scenes (
    room_id BIGINT NOT NULL REFERENCES rooms (id) ON DELETE CASCADE,
    scene_id BIGINT NOT NULL,
    payload JSONB NOT NULL,
    PRIMARY KEY (room_id, scene_id)
);

ALTER TABLE room_maps DROP CONSTRAINT room_maps_pkey;
ALTER TABLE room_maps DROP CONSTRAINT room_maps_image_id_key;
ALTER TABLE room_maps ADD PRIMARY KEY (image_id);
ALTER TABLE room_maps ADD COLUMN created_at TIMESTAMPTZ NOT NULL DEFAULT now();

CREATE INDEX room_maps_by_room ON room_maps (room_id);
