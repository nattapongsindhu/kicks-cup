-- Keep production navigation aligned with the reviewed seed snapshot.
-- Competition rows and cup records are imported by import_seed after deployment.
UPDATE app_meta
SET value = (
    SELECT jsonb_agg(
        CASE section->>'title'
            WHEN 'Youth Cup' THEN jsonb_set(
                section,
                '{items}',
                '[
                  {"type":"competition","id":"singha-junior-cup-u13","label":"Singha Junior Cup (U13)","subtitle":"(à¸ªà¸´à¸‡à¸«à¹Œ à¸ˆà¸¹à¹€à¸™à¸µà¸¢à¸£à¹Œ à¸„à¸±à¸ž)"},
                  {"type":"competition","id":"chang-junior-cup-u13","label":"Chang Junior Cup (U13)","subtitle":"(à¸Šà¹‰à¸²à¸‡ à¸ˆà¸¹à¹€à¸™à¸µà¸¢à¸£à¹Œ à¸„à¸±à¸ž)"},
                  {"type":"competition","id":"thai-youth-fa-cup-u17","label":"Coke Cup (U17)","subtitle":"(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¹€à¸¢à¸²à¸§à¸Šà¸™ à¹‚à¸„à¹‰à¸à¸„à¸±à¸ž)"},
                  {"type":"competition","id":"thai-youth-league-cup-u18","label":"7HD Champion Cup (U18)","subtitle":"(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¸™à¸±à¸à¹€à¸£à¸µà¸¢à¸™ à¸Šà¹ˆà¸­à¸‡ 7 à¸ªà¸µ)"},
                  {"type":"competition","id":"bcfc-youth-cup-u18","label":"BCFC Youth Cup (U18)","subtitle":"(à¸ªà¹‚à¸ªà¸¡à¸£à¸šà¸²à¸‡à¸à¸­à¸à¸‹à¸´à¸•à¸µà¹‰ à¸¢à¸¹à¸˜ à¸„à¸±à¸ž)"},
                  {"type":"competition","id":"bgpu-youth-cup-u19","label":"BGPU Youth Cup (U19)","subtitle":"(à¸ªà¹‚à¸¡à¸ªà¸£à¸šà¸²à¸‡à¸à¸­à¸à¸à¸¥à¹Šà¸²à¸ª à¸¢à¸¹à¸˜ à¸„à¸±à¸ž)"}
                ]'::jsonb
            )
            WHEN 'College Cup' THEN jsonb_set(
                section,
                '{items}',
                '[
                  {"type":"competition","id":"thai-student-games-u18","label":"Thailand Student Games (U18)","subtitle":"(à¸à¸µà¸¬à¸²à¸™à¸±à¸à¹€à¸£à¸µà¸¢à¸™à¹à¸«à¹ˆà¸‡à¸Šà¸²à¸•à¸´ à¹‚à¸”à¸¢ à¸à¸£à¸¡à¸žà¸¥à¸¯)"},
                  {"type":"competition","id":"thai-national-youth-games-u18","label":"National Youth Games (U18)","subtitle":"(à¸à¸µà¸¬à¸²à¹€à¸¢à¸²à¸§à¸Šà¸™à¹à¸«à¹ˆà¸‡à¸Šà¸²à¸•à¸´ à¹‚à¸”à¸¢ à¸à¸à¸—.)"},
                  {"type":"competition","id":"thai-college-cup-u19","label":"R-Cheewa Games (U19)","subtitle":"(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¸­à¸²à¸Šà¸µà¸§à¸°à¹€à¸à¸¡à¸ªà¹Œ)"},
                  {"type":"competition","id":"thai-university-cup-u23","label":"U-Champion Cup (23)","subtitle":"(à¸Ÿà¸¸à¸•à¸šà¸­à¸¥à¸¢à¸¹à¸¥à¸µà¸, à¸£à¸°à¸”à¸±à¸šà¸¡à¸«à¸²à¸§à¸´à¸—à¸¢à¸²à¸¥à¸±à¸¢)"}
                ]'::jsonb
            )
            ELSE section
        END
    )::text
    FROM jsonb_array_elements(value::jsonb) AS section
)
WHERE key = 'nav_json';
