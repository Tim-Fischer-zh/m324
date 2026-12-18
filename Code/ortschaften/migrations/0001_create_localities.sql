-- Localities of the ortschaften service (US 1, US 2).
-- Same rules as NewLocality::validate in src/model/mod.rs, except
-- "founding date not in the future": a CHECK must not depend on the current date.

CREATE TABLE localities (
    id            BIGINT  GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name          TEXT    NOT NULL,
    postal_code   TEXT    NOT NULL,
    founding_date DATE    NOT NULL,
    population    INTEGER NOT NULL,

    CONSTRAINT localities_name_check
        CHECK (btrim(name) <> '' AND char_length(name) <= 100),
    CONSTRAINT localities_postal_code_check
        CHECK (postal_code ~ '^[1-9][0-9]{3}$'),
    -- US 1 AK 7: no duplicate postal codes. The service maps a violation of
    -- this constraint to a clear message for the administrator.
    CONSTRAINT localities_postal_code_key
        UNIQUE (postal_code),
    CONSTRAINT localities_population_check
        CHECK (population >= 0)
);
