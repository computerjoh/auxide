# Security policy

Auxide is a small self-hosted project and has no bug-bounty program. Please report a suspected
vulnerability privately through GitHub's **Report a vulnerability** feature rather than a public
issue. Do not include a real Discord token, private media URL, server log containing credentials,
or exploit against infrastructure you do not own.

Only the newest release and current `main` branch receive security fixes. Reset a compromised
Discord token immediately in the Discord Developer Portal, even if you have removed it from Git.
Use `auxide-credential rotate` on NixOS. With Docker Compose, [replace the local token file
and recreate the bot](docs/docker-compose.md#change-the-configuration-or-token).

The supported threat model assumes trusted host and Docker administrators, an unprivileged bot,
private Discord installation or an explicit server allowlist, no public observability port, and
public unauthenticated YouTube sources. Cookies, Google/Spotify accounts, DRM-protected sources,
and arbitrary executables are not supported inputs.
