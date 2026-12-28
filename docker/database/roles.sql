-- Two database roles beside the owner, who is the only one that can change tables. `bin/setup-secrets database` runs this
-- as the owner, with a new password for one or both as psql variables. Safe to run again: it sets the rights anew, and
-- leaves the password of a role it got none for.
\set ON_ERROR_STOP on
begin;

select format('create role %I login', name) from unnest(array['web', 'backup']) name
where not exists (select from pg_roles where rolname = name) \gexec
\if :{?web_password}
    select format('alter role web login password %L', :'web_password') \gexec
\endif
\if :{?backup_password}
    select format('alter role backup login password %L', :'backup_password') \gexec
\endif
alter role backup set default_transaction_read_only = on;

revoke create on schema public from public;
grant usage on schema public to web, backup;

-- web: the rows, never the tables themselves.
grant select, insert, update, delete on all tables in schema public to web;
grant usage, select on all sequences in schema public to web;
-- Which migrations ran is the owner's business. A database that never had a release has no such table yet; there a migration does it.
select 'revoke insert, update, delete on migrations from web' where to_regclass('public.migrations') is not null \gexec

-- backup: reads everything, changes nothing.
grant select on all tables in schema public to backup;
grant select on all sequences in schema public to backup;

-- The same for every table that a later migration makes.
alter default privileges in schema public grant select, insert, update, delete on tables to web;
alter default privileges in schema public grant usage, select on sequences to web;
alter default privileges in schema public grant select on tables to backup;
alter default privileges in schema public grant select on sequences to backup;

commit;
