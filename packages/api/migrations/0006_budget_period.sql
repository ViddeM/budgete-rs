-- Household-configurable budget / salary period used to frame analytics.
-- All columns nullable (except the bool) — absent period_unit means the
-- household has never configured a budget period.
ALTER TABLE households ADD COLUMN period_unit            TEXT;
ALTER TABLE households ADD COLUMN period_count           INT;
ALTER TABLE households ADD COLUMN period_anchor          DATE;
ALTER TABLE households ADD COLUMN period_respect_red_days BOOLEAN NOT NULL DEFAULT false;
