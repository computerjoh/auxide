# Run Auxide with Docker Compose

You need an x86-64 Linux host with Docker Engine, the `docker compose` plugin, Bash,
and curl. You also need permission to add a bot to your Discord server. No Nix,
source checkout, or inbound ports are required.

Compose runs the bot and its YouTube token provider from the same release image.
They share a private loopback interface. Only the bot receives your Discord token.

## 1. Download a release

Choose a [release](https://github.com/joshcazalas/auxide/releases) that includes
`compose.yaml` and `config.example.toml`. Enter its tag (including the `v`) when prompted.
Run these commands in Bash from a directory you own.

```bash
mkdir -m 700 auxide && cd auxide
read -rp 'Release tag (vX.Y.Z): ' tag
release="https://github.com/joshcazalas/auxide/releases/download/$tag"
curl -fLO "$release/compose.yaml"
curl -fLO "$release/config.example.toml"
cp config.example.toml config.toml
chmod 644 config.toml
mkdir -m 700 secrets
```

Keep this directory for upgrades. The example works unchanged for a private bot.
Leave `discord.token_file` and `youtube.po_token_base_url` at their defaults.
The Compose file in a source checkout targets a local development build.

## 2. Set up Discord

Follow [the Discord application steps](operator-guide.md#1-finish-the-discord-application)
and return here before the NixOS section. Use a dedicated application with **Public Bot**
disabled. Install it in your server with the `bot` and `applications.commands` scopes.

Paste the bot token at the hidden prompt and press Enter.

```bash
read -rsp 'Discord bot token: ' token
printf '\n'
printf '%s\n' "$token" > secrets/discord.token
unset token
chmod 644 secrets/discord.token
```

Compose mounts the files read-only with their host permissions. The container runs
as UID 65532, so it needs read access. Keep the `auxide` and `secrets` directories
private (mode `700`) so other host users cannot reach the files. The token is stored
in plaintext on disk. Keep it out of Git, shell history, and shared backups.

## 3. Register commands and start the bot

Run each command after the previous one succeeds. The first run pulls the image
and waits for the provider to become healthy.

```bash
docker compose run --rm auxide check-config
docker compose run --rm auxide register-commands
docker compose up -d
docker compose ps
docker compose logs --tail=50 auxide
```

`check-config` validates TOML without reading the token. Registration uses the token
to replace this application's global slash commands. Repeat registration only when
the command definitions change. Adding another server needs no extra registration.

Look for a healthy `provider` and a running `auxide`. Join a voice channel in Discord,
try `/help`, then use `/play` with a song name or a public YouTube URL.

## Upgrade or roll back

Releases never update your running bot automatically. Read the new release notes
first. Use `/export` if you want to save the queue before restarting.

From your installation directory, download just the new Compose file. Keep your
existing `config.toml` and `secrets/discord.token`.

```bash
read -rp 'New release tag (vX.Y.Z): ' tag
curl -fL "https://github.com/joshcazalas/auxide/releases/download/$tag/compose.yaml" -o compose.next.yaml &&
  docker compose -f compose.next.yaml pull &&
  cp compose.yaml compose.previous.yaml &&
  mv compose.next.yaml compose.yaml &&
  docker compose up -d
```

Check `docker compose ps` and the bot logs. If commands changed, run
`docker compose run --rm auxide register-commands` again. To roll back, restore
any configuration you changed, then run the following and re-register if needed.

```bash
cp compose.previous.yaml compose.yaml
docker compose up -d
```

## Change the configuration or token

Edit `config.toml` or reset the token in the Discord Developer Portal and repeat
the hidden prompt in step 2. Recreate the bot to pick up replaced files.

```bash
docker compose run --rm auxide check-config
docker compose up -d --force-recreate --no-deps auxide
```

## Troubleshooting

- **The download returns 404.** Check the tag and the release's asset list. Releases
  through `v1.0.0` predate Compose support.
- **Registration fails.** Check that **Public Bot** is off, the token belongs to
  this application, and both mounted files are readable by the container.
- **Commands work but audio fails.** Check **View Channels**, **Connect**, and
  **Speak** in the voice channel. Test YouTube separately with
  `docker compose run --rm auxide youtube-probe 'https://www.youtube.com/watch?v=VIDEO_ID'`,
  replacing `VIDEO_ID` with a public video ID.
- **The provider is unhealthy.** Check `docker compose ps` and recreate both
  services with `docker compose up -d --force-recreate`. Provider logging is
  disabled because its output can include generated tokens.

To stop and remove both containers, run `docker compose down`. The local files remain.
