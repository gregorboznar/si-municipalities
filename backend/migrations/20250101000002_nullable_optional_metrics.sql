-- Dovolimo NULL za neobvezne kazalnike, kadar uradni vir (npr. ZRSZ brezposelnost po 2016)
-- še ni povezan v ETL, da ne zapisujemo zavajajočih ničel (0,0 %).
ALTER TABLE demographics
    ALTER COLUMN unemployment_rate DROP NOT NULL;
