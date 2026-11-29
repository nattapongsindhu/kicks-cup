-- Keep the production sidebar in Neon aligned with the reviewed seed navigation.
WITH current_nav AS (
    SELECT value::jsonb AS sections
    FROM app_meta
    WHERE key = 'nav_json'
), updated_nav AS (
    SELECT jsonb_agg(
        CASE
            WHEN section->>'title' = 'National League' THEN
                jsonb_set(
                    section,
                    '{items}',
                    COALESCE((
                        SELECT jsonb_agg(item ORDER BY item_order)
                        FROM jsonb_array_elements(section->'items') WITH ORDINALITY AS entries(item, item_order)
                        WHERE item->>'id' <> 'thai-champion-cup'
                    ), '[]'::jsonb)
                )
            ELSE section
        END
        ORDER BY section_order
    ) AS sections
    FROM current_nav,
         jsonb_array_elements(current_nav.sections) WITH ORDINALITY AS entries(section, section_order)
)
UPDATE app_meta
SET value = replace(
    replace(
        replace(
            replace(
                replace(updated_nav.sections::text,
                    'U21 PEA Youngster Cup', 'U21 PEA Youngster League'),
                'U18 Daily News Cup', 'U18 Daily News Cup'),
            'U16 Daily News Cup', 'U16 Daily News Cup'),
        'U14 Daily News Cup', 'U14 Daily News Cup'),
    'Vocational Game (U19)', 'R-Cheewa Games (U19)')
FROM updated_nav
WHERE key = 'nav_json';

UPDATE app_meta
SET value = replace(value, '(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¸¡à¸«à¸²à¸§à¸´à¸—à¸¢à¸²à¸¥à¸±à¸¢)', '(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¸¢à¸¹à¸¥à¸µà¸, à¸£à¸°à¸”à¸±à¸šà¸¡à¸«à¸²à¸§à¸´à¸—à¸¢à¸²à¸¥à¸±à¸¢)')
WHERE key = 'nav_json';
