-- Sample data for the development Umami. Run by the "seed" service of compose.yml.
--
-- Safe to run again: accounts, teams and Websites are updated in place, and the traffic is
-- replaced by a new one that covers the last 60 days. Traffic is also written for the next
-- 7 days: Dashi asks for data up to the current time, so the numbers grow while it runs.

\set api_key umami_DashiDevelopmentOnly000000000000
\set username dashi
\set password dashi

\set days_before 60
\set days_after 7

begin;

set local client_min_messages = warning;
set local timezone = 'UTC';
select setseed(0.42) \g /dev/null

create extension if not exists pgcrypto;

-- Umami only accepts ids with the version and variant bits of a real UUID.
create function pg_temp.sample_id(label text) returns uuid language sql immutable as $$
  select overlay(overlay(md5('dashi:' || label) placing '4' from 13) placing '8' from 17)::uuid
$$;

-- Accounts

insert into "user" (user_id, username, password, role, updated_at)
values
  (pg_temp.sample_id('user:dashi'), :'username', crypt(:'password', gen_salt('bf', 10)), 'user', now()),
  (pg_temp.sample_id('user:colleague'), 'colleague', crypt(:'password', gen_salt('bf', 10)), 'user', now())
on conflict (user_id) do update set username = excluded.username, password = excluded.password;

-- Umami stores the unsalted SHA-512 of an API key, so a known key can be written directly.
insert into api_key (api_key_id, user_id, name, key_hash, key_prefix)
values (
  pg_temp.sample_id('api-key'),
  pg_temp.sample_id('user:dashi'),
  'Dashi development',
  encode(sha512(:'api_key'::bytea), 'hex'),
  left(:'api_key', 14)
)
on conflict (api_key_id) do update
set key_hash = excluded.key_hash, key_prefix = excluded.key_prefix;

-- "dashi" owns the first team and is a plain member of the second one.
insert into team (team_id, name, access_code, updated_at)
values
  (pg_temp.sample_id('team:studio'), 'Studio', 'team_dashi_studio', now()),
  (pg_temp.sample_id('team:agency'), 'Agency', 'team_dashi_agency', now())
on conflict (team_id) do update set name = excluded.name;

insert into team_user (team_user_id, team_id, user_id, role, updated_at)
values
  (pg_temp.sample_id('member:studio:dashi'), pg_temp.sample_id('team:studio'), pg_temp.sample_id('user:dashi'), 'team-owner', now()),
  (pg_temp.sample_id('member:agency:colleague'), pg_temp.sample_id('team:agency'), pg_temp.sample_id('user:colleague'), 'team-owner', now()),
  (pg_temp.sample_id('member:agency:dashi'), pg_temp.sample_id('team:agency'), pg_temp.sample_id('user:dashi'), 'team-member', now())
on conflict (team_user_id) do update set role = excluded.role;

-- Websites

create temporary table sample_website on commit drop as
select pg_temp.sample_id('website:' || domain) as website_id, w.*
from (values
  -- name, domain, team, visits per day, visitors to draw from, bounce rate, growth over the 60 days, first day
  ('Atlas Docs',        'docs.atlas.example',       null,     900,  9000, 0.42,  0.6, -60),
  ('Atlas',             'atlas.example',            null,     420,  5200, 0.55,  0.3, -60),
  ('Blue Kettle',       'bluekettle.example',       null,     140,  1500, 0.38, -0.4, -60),
  ('Café Lumière',      'cafe-lumiere.example',     null,      60,   600, 0.61,  0.1, -60),
  ('Cartography Weekly','cartography.example',      null,      85,   900, 0.47,  0.2, -60),
  ('Dune Radio',        'duneradio.example',        null,      40,   350, 0.52, -0.1, -60),
  ('Ember & Oak',       'emberandoak.example',      null,      32,   300, 0.35,  0.5, -60),
  ('Field Notes',       'fieldnotes.example',       null,      18,   160, 0.66,  0.0, -60),
  ('Glasshouse',        'glasshouse.example',       null,      75,   800, 0.44,  0.9, -60),
  ('Harbor Lane',       'harborlane.example',       null,      22,   240, 0.58, -0.3, -60),
  ('Inkwell',           'inkwell.example',          null,      15,    90, 0.30,  0.2, -60),
  ('Juniper Studio',    'juniper.example',          null,      28,   260, 0.49,  0.1, -60),
  ('Kite Festival',     'kitefestival.example',     null,     110,  2400, 0.71, -0.7, -60),
  ('Lighthouse Keepers','lighthouse.example',       null,       9,    60, 0.40,  0.0, -60),
  ('Meridian',          'meridian.example',         null,      55,   500, 0.46,  0.4, -60),
  ('Northern Bakery',   'northernbakery.example',   null,      12,   110, 0.63,  0.1, -60),
  ('Orchard',           'orchard.example',          null,      34,   310, 0.51,  0.0, -60),
  ('Paper Planes',      'paperplanes.example',      null,       5,    40, 0.57,  0.3, -60),
  ('Quiet Harbor',      'quietharbor.example',      null,       0,     0, 0.00,  0.0, -60),
  ('Riverbank',         'riverbank.example',        null,      48,   450, 0.43, -0.2, -60),
  ('Saltwater',         'saltwater.example',        null,     0.5,    12, 0.50,  0.0, -60),
  ('The Long Winding Journal of Small Mountain Railways', 'small-mountain-railways.journal.example', null, 26, 210, 0.39, 0.2, -60),
  ('Umbra (launched this week)', 'umbra.example',   null,      70,   700, 0.48,  0.0,  -3),
  ('Studio Portfolio',  'studio.example',           'studio',  95,  1000, 0.45,  0.5, -60),
  ('Studio Shop',       'shop.studio.example',      'studio', 160,  1700, 0.33,  0.2, -60),
  ('Agency Client',     'client.agency.example',    'agency',  65,   620, 0.54,  0.1, -60)
) as w (name, domain, team, visits_per_day, visitors, bounce_rate, growth, first_day);

insert into website (website_id, name, domain, user_id, team_id, created_by, created_at, updated_at)
select
  website_id,
  name,
  domain,
  case when team is null then pg_temp.sample_id('user:dashi') end,
  case when team is not null then pg_temp.sample_id('team:' || team) end,
  pg_temp.sample_id(case when team = 'agency' then 'user:colleague' else 'user:dashi' end),
  date_trunc('day', now()) + first_day * interval '1 day',
  now()
from sample_website
on conflict (website_id) do update
set name = excluded.name, domain = excluded.domain, user_id = excluded.user_id, team_id = excluded.team_id;

-- Traffic: visits first, then the Views of each visit

create temporary table sample_visit on commit drop as
with day as materialized (
  select
    w.*,
    date_trunc('day', now()) + d * interval '1 day' as starts_at,
    round(
      w.visits_per_day
      * (1 + w.growth * d / 60.0)
      * case when extract(isodow from date_trunc('day', now()) + d * interval '1 day') > 5 then 0.6 else 1.1 end
      * (0.8 + 0.4 * random())
    )::int as visits
  from sample_website w, generate_series(-:days_before, :days_after) d
  where d >= w.first_day
)
select
  day.website_id,
  day.domain,
  gen_random_uuid() as visit_id,
  -- Few visitors come often and many come once or twice.
  pg_temp.sample_id(day.domain || ':visitor:' || floor(day.visitors * power(random(), 1.6))::int) as session_id,
  -- Quiet nights, busiest in the early afternoon.
  day.starts_at + mod((2 + 8 * (random() + random() + random()))::numeric, 24) * interval '1 hour' as started_at,
  case when random() < day.bounce_rate then 1 else 2 + floor(6 * random() * random())::int end as views,
  random() < 0.08 as has_custom_event
from day, lateral generate_series(1, day.visits);

delete from website_event where website_id in (select website_id from sample_website);
delete from session where website_id in (select website_id from sample_website);

insert into session (session_id, website_id, browser, os, device, screen, language, country, created_at)
select
  session_id,
  website_id,
  (array['chrome', 'chrome', 'firefox', 'safari'])[1 + floor(4 * random())::int],
  (array['Windows 10', 'Mac OS', 'Linux', 'Android OS'])[1 + floor(4 * random())::int],
  (array['desktop', 'laptop', 'mobile'])[1 + floor(3 * random())::int],
  '1920x1080',
  'en-US',
  (array['FR', 'US', 'DE', 'GB', 'JP'])[1 + floor(5 * random())::int],
  min(started_at)
from sample_visit
group by session_id, website_id;

insert into website_event (event_id, website_id, session_id, visit_id, created_at, url_path, page_title, hostname, event_type)
select
  gen_random_uuid(),
  website_id,
  session_id,
  visit_id,
  started_at + ((view_number - 1) * 45 + 30 * random()) * interval '1 second',
  (array['/', '/about', '/pricing', '/blog', '/blog/hello', '/contact'])[1 + floor(6 * random())::int],
  'Sample page',
  domain,
  1
from sample_visit, lateral generate_series(1, views) as view_number;

-- Custom events, which are not Views.
insert into website_event (event_id, website_id, session_id, visit_id, created_at, url_path, page_title, hostname, event_type, event_name)
select gen_random_uuid(), website_id, session_id, visit_id, started_at + interval '40 seconds', '/', 'Sample page', domain, 2, 'signup'
from sample_visit
where has_custom_event;

commit;

analyze session;
analyze website_event;

\echo
\echo 'Umami is ready with sample data.'
\echo '  Server URL:' :server_url
\echo '  API key:   ' :api_key
\echo '  Web login: ' :username / :password
