-- Screenings and sold tickets.
CREATE TABLE sessions (
    id     INTEGER PRIMARY KEY,
    film   TEXT    NOT NULL,
    hall   INTEGER NOT NULL,
    seats  INTEGER NOT NULL CHECK (seats > 0)
);

CREATE TABLE tickets (
    id              INTEGER PRIMARY KEY,
    session_id      INTEGER NOT NULL REFERENCES sessions (id),
    seat            INTEGER NOT NULL,
    price           INTEGER NOT NULL,
    -- The key the box office sends. Repeating a request with the same key
    -- must not sell a second ticket.
    idempotency_key TEXT    NOT NULL UNIQUE,
    UNIQUE (session_id, seat)
);
