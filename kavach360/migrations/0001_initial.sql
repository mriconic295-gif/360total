-- Apply to the Supabase project's PostgreSQL database.
create extension if not exists pgcrypto;

create table if not exists organizations (
  id uuid primary key default gen_random_uuid(),
  name text not null,
  created_at timestamptz not null default now()
);
create table if not exists organization_members (
  organization_id uuid not null references organizations(id) on delete cascade,
  user_id uuid not null references auth.users(id) on delete cascade,
  role text not null check (role in ('owner','admin','analyst','viewer')),
  created_at timestamptz not null default now(),
  primary key (organization_id, user_id)
);
create table if not exists devices (
  id uuid primary key default gen_random_uuid(),
  organization_id uuid not null references organizations(id) on delete cascade,
  display_name text not null,
  os text not null check (os in ('linux','windows','macos','android','other')),
  agent_version text,
  status text not null default 'pending' check (status in ('pending','active','revoked','offline')),
  last_seen_at timestamptz,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create table if not exists security_events (
  event_id uuid primary key,
  device_id uuid not null references devices(id) on delete cascade,
  event_type text not null,
  observed_at timestamptz not null,
  severity text not null check (severity in ('info','low','medium','high','critical')),
  summary text not null,
  attributes jsonb not null default '{}'::jsonb,
  received_at timestamptz not null default now()
);
create index if not exists security_events_device_time_idx on security_events(device_id, observed_at desc);
create index if not exists security_events_received_idx on security_events(received_at desc);
create table if not exists alerts (
  id uuid primary key default gen_random_uuid(),
  organization_id uuid not null references organizations(id) on delete cascade,
  device_id uuid references devices(id) on delete set null,
  event_id uuid references security_events(event_id) on delete set null,
  rule_id text not null,
  severity text not null,
  title text not null,
  status text not null default 'open' check (status in ('open','triaged','resolved','false_positive')),
  created_at timestamptz not null default now()
);
create table if not exists incidents (
  id uuid primary key default gen_random_uuid(),
  organization_id uuid not null references organizations(id) on delete cascade,
  title text not null,
  severity text not null,
  status text not null default 'open',
  assigned_to uuid references auth.users(id) on delete set null,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now()
);
create table if not exists security_policies (
  id uuid primary key default gen_random_uuid(),
  organization_id uuid not null references organizations(id) on delete cascade,
  name text not null,
  policy_json jsonb not null default '{}'::jsonb,
  enabled boolean not null default true,
  version bigint not null default 1,
  updated_at timestamptz not null default now()
);
create table if not exists audit_logs (
  id uuid primary key default gen_random_uuid(),
  organization_id uuid references organizations(id) on delete set null,
  actor_user_id uuid references auth.users(id) on delete set null,
  action text not null,
  target_type text,
  target_id text,
  details jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);
create table if not exists developer_revocations (
  id uuid primary key default gen_random_uuid(),
  scope text not null check (scope in ('global','organization','device')),
  organization_id uuid references organizations(id) on delete cascade,
  device_id uuid references devices(id) on delete cascade,
  reason text not null,
  signed_command text not null,
  revoked_at timestamptz not null default now(),
  expires_at timestamptz
);

-- RLS is enabled now; add policy-specific policies before exposing tables to clients.
alter table organizations enable row level security;
alter table organization_members enable row level security;
alter table devices enable row level security;
alter table security_events enable row level security;
alter table alerts enable row level security;
alter table incidents enable row level security;
alter table security_policies enable row level security;
alter table audit_logs enable row level security;
alter table developer_revocations enable row level security;

-- Membership helper used by tenant-scoped policies.
create or replace function public.is_org_member(target_org uuid)
returns boolean language sql stable security definer set search_path = public
as $$ select exists (select 1 from organization_members m where m.organization_id = target_org and m.user_id = auth.uid()) $$;

create policy org_member_select on organizations for select using (public.is_org_member(id));
create policy member_self_select on organization_members for select using (user_id = auth.uid() or public.is_org_member(organization_id));
create policy devices_org_select on devices for select using (public.is_org_member(organization_id));
create policy events_org_select on security_events for select using (exists (select 1 from devices d where d.id = device_id and public.is_org_member(d.organization_id)));
create policy alerts_org_select on alerts for select using (public.is_org_member(organization_id));
create policy incidents_org_select on incidents for select using (public.is_org_member(organization_id));
create policy policies_org_select on security_policies for select using (public.is_org_member(organization_id));
create policy audit_org_select on audit_logs for select using (organization_id is not null and public.is_org_member(organization_id));
create policy revocation_org_select on developer_revocations for select using (organization_id is not null and public.is_org_member(organization_id));

-- Writes are intentionally routed through the authenticated Rust service in this milestone.
-- Never put Supabase service-role credentials in the browser or endpoint agent.
