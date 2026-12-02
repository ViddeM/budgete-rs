-- ---------------------------------------------------------------------------
-- Example data for local development (LOCAL_MODE=true).
--
-- Populates the built-in local household
-- (00000000-0000-0000-0000-000000000002) with a two-level category tree,
-- two projects (groups) and a set of already-classified transactions spread
-- across Aug–Dec 2026, so the Dashboard, Classify, Projects and Analytics
-- pages all have realistic data to show.
--
-- Conventions (see AGENTS.md):
--   * amount < 0 = expense, amount > 0 = income (SEK).
--   * category_id set on every row  => everything is already classified.
--   * one category (Savings) is flagged ignored = true to exercise the
--     "excluded from totals" behaviour.
--
-- Safe to run more than once: every statement is idempotent
-- (ON CONFLICT DO NOTHING on fixed ids / the per-household dedup index).
--
-- Apply with:
--   psql postgres://budgete:budgete@localhost:5432/budgete -f packages/api/seed/example_data.sql
--
-- To start from a clean slate (deletes ALL data for the local household first),
-- run this before the command above:
--   psql postgres://budgete:budgete@localhost:5432/budgete -c "\
--     DELETE FROM transactions WHERE household_id='00000000-0000-0000-0000-000000000002'; \
--     DELETE FROM groups       WHERE household_id='00000000-0000-0000-0000-000000000002'; \
--     DELETE FROM categories   WHERE household_id='00000000-0000-0000-0000-000000000002';"
-- ---------------------------------------------------------------------------

BEGIN;

-- --- Household + local user (normally created at startup in LOCAL_MODE) -----
INSERT INTO households (id, name, invite_code)
VALUES ('00000000-0000-0000-0000-000000000002', 'Local Household', 'LOCAL-SEED')
ON CONFLICT (id) DO NOTHING;

INSERT INTO users (id, provider, provider_id, name, household_id)
VALUES ('00000000-0000-0000-0000-000000000001', 'local', 'local', 'Local User',
        '00000000-0000-0000-0000-000000000002')
ON CONFLICT (id) DO NOTHING;

-- --- Top-level categories ---------------------------------------------------
INSERT INTO categories (id, household_id, name, color, parent_id, ignored) VALUES
  ('c0000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', 'Food',      '#ef4444', NULL, false),
  ('c0000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000002', 'Transport', '#3b82f6', NULL, false),
  ('c0000000-0000-0000-0000-000000000003', '00000000-0000-0000-0000-000000000002', 'Housing',   '#8b5cf6', NULL, false),
  ('c0000000-0000-0000-0000-000000000004', '00000000-0000-0000-0000-000000000002', 'Shopping',  '#ec4899', NULL, false),
  ('c0000000-0000-0000-0000-000000000005', '00000000-0000-0000-0000-000000000002', 'Leisure',   '#f59e0b', NULL, false),
  ('c0000000-0000-0000-0000-000000000006', '00000000-0000-0000-0000-000000000002', 'Income',    '#16a34a', NULL, false),
  ('c0000000-0000-0000-0000-000000000007', '00000000-0000-0000-0000-000000000002', 'Savings',   '#64748b', NULL, true)
ON CONFLICT (id) DO NOTHING;

-- --- Subcategories ----------------------------------------------------------
INSERT INTO categories (id, household_id, name, color, parent_id, ignored) VALUES
  ('c0000000-0000-0000-0001-000000000001', '00000000-0000-0000-0000-000000000002', 'Groceries',        '#ef4444', 'c0000000-0000-0000-0000-000000000001', false),
  ('c0000000-0000-0000-0001-000000000002', '00000000-0000-0000-0000-000000000002', 'Restaurants',      '#f87171', 'c0000000-0000-0000-0000-000000000001', false),
  ('c0000000-0000-0000-0001-000000000003', '00000000-0000-0000-0000-000000000002', 'Coffee',           '#fca5a5', 'c0000000-0000-0000-0000-000000000001', false),
  ('c0000000-0000-0000-0001-000000000004', '00000000-0000-0000-0000-000000000002', 'Public transport', '#3b82f6', 'c0000000-0000-0000-0000-000000000002', false),
  ('c0000000-0000-0000-0001-000000000005', '00000000-0000-0000-0000-000000000002', 'Fuel',             '#60a5fa', 'c0000000-0000-0000-0000-000000000002', false),
  ('c0000000-0000-0000-0001-000000000006', '00000000-0000-0000-0000-000000000002', 'Rent',             '#8b5cf6', 'c0000000-0000-0000-0000-000000000003', false),
  ('c0000000-0000-0000-0001-000000000007', '00000000-0000-0000-0000-000000000002', 'Electricity',      '#a78bfa', 'c0000000-0000-0000-0000-000000000003', false),
  ('c0000000-0000-0000-0001-000000000008', '00000000-0000-0000-0000-000000000002', 'Internet',         '#c4b5fd', 'c0000000-0000-0000-0000-000000000003', false),
  ('c0000000-0000-0000-0001-000000000009', '00000000-0000-0000-0000-000000000002', 'Clothes',          '#ec4899', 'c0000000-0000-0000-0000-000000000004', false),
  ('c0000000-0000-0000-0001-00000000000a', '00000000-0000-0000-0000-000000000002', 'Electronics',      '#f472b6', 'c0000000-0000-0000-0000-000000000004', false),
  ('c0000000-0000-0000-0001-00000000000b', '00000000-0000-0000-0000-000000000002', 'Streaming',        '#f59e0b', 'c0000000-0000-0000-0000-000000000005', false),
  ('c0000000-0000-0000-0001-00000000000c', '00000000-0000-0000-0000-000000000002', 'Events',           '#fbbf24', 'c0000000-0000-0000-0000-000000000005', false),
  ('c0000000-0000-0000-0001-00000000000d', '00000000-0000-0000-0000-000000000002', 'Gym',              '#fcd34d', 'c0000000-0000-0000-0000-000000000005', false),
  ('c0000000-0000-0000-0001-00000000000e', '00000000-0000-0000-0000-000000000002', 'Salary',           '#16a34a', 'c0000000-0000-0000-0000-000000000006', false),
  ('c0000000-0000-0000-0001-00000000000f', '00000000-0000-0000-0000-000000000002', 'Refunds',          '#4ade80', 'c0000000-0000-0000-0000-000000000006', false),
  ('c0000000-0000-0000-0001-000000000010', '00000000-0000-0000-0000-000000000002', 'Savings transfer', '#64748b', 'c0000000-0000-0000-0000-000000000007', true)
ON CONFLICT (id) DO NOTHING;

-- --- Projects (groups) ------------------------------------------------------
INSERT INTO groups (id, household_id, name, description) VALUES
  ('d0000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-000000000002', 'Italy Trip 2026', 'Long weekend in Rome'),
  ('d0000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-000000000002', 'Home Office',     'Desk setup refresh')
ON CONFLICT (id) DO NOTHING;

-- --- Transactions (all classified) -----------------------------------------
-- dedup_hash is a readable per-row label; the (household_id, dedup_hash)
-- unique index makes re-running this file a no-op for rows already present.
INSERT INTO transactions
    (household_id, date, description, amount, source, currency, is_pending, category_id, dedup_hash)
SELECT
    '00000000-0000-0000-0000-000000000002',
    v.d::date, v.descr, v.amount, v.source, 'SEK', false, v.cat::uuid,
    'seed|' || v.d || '|' || v.descr
FROM (VALUES
  -- August 2026
  ('2026-08-01', 'Hyra lägenhet',        -12000.00, 'nordea', 'c0000000-0000-0000-0001-000000000006'),
  ('2026-08-03', 'ICA Maxi',               -842.50, 'nordea', 'c0000000-0000-0000-0001-000000000001'),
  ('2026-08-07', 'Ristorante Prego',       -540.00, 'amex',   'c0000000-0000-0000-0001-000000000002'),
  ('2026-08-10', 'SL Månadskort',          -970.00, 'nordea', 'c0000000-0000-0000-0001-000000000004'),
  ('2026-08-12', 'Espresso House',          -62.00, 'amex',   'c0000000-0000-0000-0001-000000000003'),
  ('2026-08-15', 'Elgiganten',            -2499.00, 'amex',   'c0000000-0000-0000-0001-00000000000a'),
  ('2026-08-18', 'Coop Konsum',            -655.20, 'nordea', 'c0000000-0000-0000-0001-000000000001'),
  ('2026-08-20', 'Netflix',                -139.00, 'amex',   'c0000000-0000-0000-0001-00000000000b'),
  ('2026-08-22', 'Vattenfall el',          -890.00, 'nordea', 'c0000000-0000-0000-0001-000000000007'),
  ('2026-08-25', 'Lön',                   32000.00, 'nordea', 'c0000000-0000-0000-0001-00000000000e'),
  ('2026-08-28', 'Månadssparande',        -4000.00, 'nordea', 'c0000000-0000-0000-0001-000000000010'),

  -- September 2026
  ('2026-09-01', 'Hyra lägenhet',        -12000.00, 'nordea', 'c0000000-0000-0000-0001-000000000006'),
  ('2026-09-04', 'ICA Maxi',               -910.75, 'amex',   'c0000000-0000-0000-0001-000000000001'),
  ('2026-09-09', 'SL Månadskort',          -970.00, 'nordea', 'c0000000-0000-0000-0001-000000000004'),
  ('2026-09-11', 'H&M',                     -799.00, 'amex',   'c0000000-0000-0000-0001-000000000009'),
  ('2026-09-14', 'Espresso House',          -58.00, 'amex',   'c0000000-0000-0000-0001-000000000003'),
  ('2026-09-17', 'Sushi Yama',             -620.00, 'amex',   'c0000000-0000-0000-0001-000000000002'),
  ('2026-09-19', 'Bahnhof Bredband',       -399.00, 'nordea', 'c0000000-0000-0000-0001-000000000008'),
  ('2026-09-21', 'Netflix',                -139.00, 'amex',   'c0000000-0000-0000-0001-00000000000b'),
  ('2026-09-23', 'SATS Gym',               -599.00, 'nordea', 'c0000000-0000-0000-0001-00000000000d'),
  ('2026-09-25', 'Lön',                   32000.00, 'nordea', 'c0000000-0000-0000-0001-00000000000e'),
  ('2026-09-27', 'Återbetalning Zalando',   349.00, 'amex',   'c0000000-0000-0000-0001-00000000000f'),

  -- October 2026
  ('2026-10-01', 'Hyra lägenhet',        -12000.00, 'nordea', 'c0000000-0000-0000-0001-000000000006'),
  ('2026-10-05', 'Coop Konsum',           -1120.40, 'nordea', 'c0000000-0000-0000-0001-000000000001'),
  ('2026-10-08', 'OKQ8 Bensin',            -720.00, 'amex',   'c0000000-0000-0000-0001-000000000005'),
  ('2026-10-10', 'SL Månadskort',          -970.00, 'nordea', 'c0000000-0000-0000-0001-000000000004'),
  ('2026-10-13', 'Filmstaden',             -260.00, 'amex',   'c0000000-0000-0000-0001-00000000000c'),
  ('2026-10-16', 'Netflix',                -139.00, 'amex',   'c0000000-0000-0000-0001-00000000000b'),
  ('2026-10-18', 'Vattenfall el',         -1050.00, 'nordea', 'c0000000-0000-0000-0001-000000000007'),
  ('2026-10-20', 'Vapiano',                -480.00, 'amex',   'c0000000-0000-0000-0001-000000000002'),
  ('2026-10-25', 'Lön',                   33000.00, 'nordea', 'c0000000-0000-0000-0001-00000000000e'),
  ('2026-10-28', 'Månadssparande',        -4000.00, 'nordea', 'c0000000-0000-0000-0001-000000000010'),

  -- November 2026 (Italy trip + home-office purchases)
  ('2026-11-01', 'Hyra lägenhet',        -12000.00, 'nordea', 'c0000000-0000-0000-0001-000000000006'),
  ('2026-11-03', 'ICA Maxi',               -980.10, 'amex',   'c0000000-0000-0000-0001-000000000001'),
  ('2026-11-06', 'SAS Flyg Rom',          -3200.00, 'amex',   'c0000000-0000-0000-0001-00000000000c'),
  ('2026-11-08', 'Hotel Roma',            -4500.00, 'amex',   'c0000000-0000-0000-0001-00000000000c'),
  ('2026-11-09', 'Trattoria Roma',         -890.00, 'amex',   'c0000000-0000-0000-0001-000000000002'),
  ('2026-11-12', 'Netflix',                -139.00, 'amex',   'c0000000-0000-0000-0001-00000000000b'),
  ('2026-11-15', 'IKEA Skrivbordsstol',   -2290.00, 'amex',   'c0000000-0000-0000-0001-00000000000a'),
  ('2026-11-18', 'Skärm Dell',            -3490.00, 'amex',   'c0000000-0000-0000-0001-00000000000a'),
  ('2026-11-20', 'Espresso House',          -65.00, 'amex',   'c0000000-0000-0000-0001-000000000003'),
  ('2026-11-25', 'Lön',                   33000.00, 'nordea', 'c0000000-0000-0000-0001-00000000000e'),
  ('2026-11-27', 'SATS Gym',               -599.00, 'nordea', 'c0000000-0000-0000-0001-00000000000d'),

  -- December 2026 (current month so far)
  ('2026-12-01', 'Hyra lägenhet',        -12000.00, 'nordea', 'c0000000-0000-0000-0001-000000000006'),
  ('2026-12-01', 'ICA Maxi',               -745.30, 'amex',   'c0000000-0000-0000-0001-000000000001'),
  ('2026-12-01', 'Espresso House',          -60.00, 'amex',   'c0000000-0000-0000-0001-000000000003'),
  ('2026-12-01', 'Bahnhof Bredband',       -399.00, 'nordea', 'c0000000-0000-0000-0001-000000000008'),
  -- Work laptop bought on card, then reimbursed by employer into the same
  -- (Electronics) category: exercises net vs. gross spend in analytics.
  ('2026-12-02', 'Apple MacBook Pro',      -8000.00, 'amex',   'c0000000-0000-0000-0001-00000000000a'),
  ('2026-12-04', 'Återbetalning laptop',    4000.00, 'nordea', 'c0000000-0000-0000-0001-00000000000a')
) AS v(d, descr, amount, source, cat)
ON CONFLICT (household_id, dedup_hash) DO NOTHING;

-- --- Tag some transactions into projects -----------------------------------
INSERT INTO transaction_groups (transaction_id, group_id)
SELECT t.id, 'd0000000-0000-0000-0000-000000000001'  -- Italy Trip 2026
FROM transactions t
WHERE t.household_id = '00000000-0000-0000-0000-000000000002'
  AND t.dedup_hash IN ('seed|2026-11-06|SAS Flyg Rom',
                       'seed|2026-11-08|Hotel Roma',
                       'seed|2026-11-09|Trattoria Roma')
ON CONFLICT DO NOTHING;

INSERT INTO transaction_groups (transaction_id, group_id)
SELECT t.id, 'd0000000-0000-0000-0000-000000000002'  -- Home Office
FROM transactions t
WHERE t.household_id = '00000000-0000-0000-0000-000000000002'
  AND t.dedup_hash IN ('seed|2026-11-15|IKEA Skrivbordsstol',
                       'seed|2026-11-18|Skärm Dell')
ON CONFLICT DO NOTHING;

COMMIT;
