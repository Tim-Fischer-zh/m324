-- Properties of the immobilien service (US 3).
-- Same rules as NewProperty::validate in src/model/mod.rs, except
-- "sale date not in the future": a CHECK must not depend on the current date.

CREATE TABLE properties (
    id             BIGINT       GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    property_type  TEXT         NOT NULL,
    rooms          NUMERIC(3,1) NOT NULL,
    living_area_m2 INTEGER      NOT NULL,
    -- Id of a locality in the ortschaften service. Deliberately no foreign key:
    -- that table lives in another database and is only read via US 2.
    locality_id    BIGINT       NOT NULL,
    sale_price_chf BIGINT       NOT NULL,
    -- NULL until the sale is completed (US 3 AK 6).
    sale_date      DATE,

    CONSTRAINT properties_property_type_check
        CHECK (property_type IN ('house', 'apartment')),
    -- Half steps from 0.5 to 99.5.
    CONSTRAINT properties_rooms_check
        CHECK (rooms > 0 AND rooms * 2 = trunc(rooms * 2)),
    CONSTRAINT properties_living_area_m2_check
        CHECK (living_area_m2 > 0),
    CONSTRAINT properties_locality_id_check
        CHECK (locality_id > 0),
    CONSTRAINT properties_sale_price_chf_check
        CHECK (sale_price_chf > 0)
);
