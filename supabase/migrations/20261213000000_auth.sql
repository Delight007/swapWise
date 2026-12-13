-- SwapWise auth persistence: profiles, linked wallets, watchlists.
-- auth.users is the Supabase-managed identity source; no session table here.

create table if not exists public.profiles (
    id uuid primary key references auth.users (id) on delete cascade,
    username text unique,
    display_name text,
    avatar_url text,
    created_at timestamptz not null default now(),
    updated_at timestamptz not null default now()
);

create table if not exists public.user_wallets (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles (id) on delete cascade,
    address text not null unique,
    is_primary boolean not null default false,
    verified_at timestamptz not null default now(),
    created_at timestamptz not null default now()
);
create index if not exists user_wallets_user_idx on public.user_wallets (user_id);

create table if not exists public.watchlists (
    id uuid primary key default gen_random_uuid(),
    user_id uuid not null references public.profiles (id) on delete cascade,
    name text not null default 'default',
    created_at timestamptz not null default now(),
    unique (user_id, name)
);

create table if not exists public.watchlist_items (
    id uuid primary key default gen_random_uuid(),
    watchlist_id uuid not null references public.watchlists (id) on delete cascade,
    mint text not null,
    note text,
    added_at timestamptz not null default now(),
    unique (watchlist_id, mint)
);
create index if not exists watchlist_items_watchlist_idx on public.watchlist_items (watchlist_id);

-- Row Level Security: owners only. Service role bypasses RLS for backend ops.
alter table public.profiles enable row level security;
alter table public.user_wallets enable row level security;
alter table public.watchlists enable row level security;
alter table public.watchlist_items enable row level security;

create policy "profiles owner select" on public.profiles
    for select using (auth.uid() = id);
create policy "profiles owner update" on public.profiles
    for update using (auth.uid() = id);
create policy "profiles owner insert" on public.profiles
    for insert with check (auth.uid() = id);

create policy "wallets owner select" on public.user_wallets
    for select using (auth.uid() = user_id);
create policy "wallets owner insert" on public.user_wallets
    for insert with check (auth.uid() = user_id);
create policy "wallets owner delete" on public.user_wallets
    for delete using (auth.uid() = user_id);

create policy "watchlists owner all" on public.watchlists
    for all using (auth.uid() = user_id) with check (auth.uid() = user_id);

create policy "watchlist_items owner all" on public.watchlist_items
    for all using (
        exists (select 1 from public.watchlists w
                where w.id = watchlist_items.watchlist_id
                  and w.user_id = auth.uid())
    ) with check (
        exists (select 1 from public.watchlists w
                where w.id = watchlist_items.watchlist_id
                  and w.user_id = auth.uid())
    );
