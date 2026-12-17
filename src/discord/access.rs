use anyhow::{Result, bail};
use serenity::model::id::UserId;

use super::BotRuntime;
use crate::config::{Config, GuildConfig};

/// Refuses the combination that would let anyone use this bot.
///
/// Serving every installed server is safe precisely because only the owner can
/// install it. If the application is also publicly installable, that reasoning
/// collapses: anyone could add it and drive it. Rather than trust the two
/// settings to be kept in agreement by hand, treat disagreement as a
/// configuration error.
pub(super) fn ensure_installation_is_a_boundary(config: &Config, bot_public: bool) -> Result<()> {
    if config.discord.allow_all_guilds && bot_public {
        bail!(
            "this application is publicly installable while discord.allow_all_guilds serves every \
             server, so anyone could add Auxide and control it. Disable Public Bot on the Bot page \
             of the Discord Developer Portal, or set discord.allow_all_guilds = false and list the \
             permitted servers in discord.guilds."
        );
    }
    Ok(())
}

impl BotRuntime {
    pub(super) fn check_access(
        &self,
        guild_id: u64,
        response_channel_id: u64,
        user_id: UserId,
        role_ids: &[u64],
    ) -> Result<()> {
        if !self.config.allows_guild(guild_id) {
            bail!("server {guild_id} is not allowlisted");
        }
        // A server with no entry of its own is unrestricted within itself, the
        // same treatment an entry with empty lists already receives. Narrowing
        // one server therefore stays possible without enumerating the others.
        if let Some(guild) = self.config.guild(guild_id) {
            // Both of these are the host's boundary rather than the server's,
            // and saying so is the difference between an administrator fixing
            // it and hunting for a Discord setting that was never involved.
            if !guild.command_channel_ids.is_empty()
                && !guild.command_channel_ids.contains(&response_channel_id)
            {
                bail!(
                    "Auxide's own configuration does not enable commands in this channel. That \
                     is set on the host that runs the bot, not in Discord."
                );
            }
            if !identity_is_authorized(guild, user_id.get(), role_ids) {
                bail!(
                    "Auxide's own configuration does not list you as permitted to control it. \
                     That is set on the host that runs the bot, not in Discord."
                );
            }
        }
        Ok(())
    }
}

fn identity_is_authorized(guild: &GuildConfig, user_id: u64, role_ids: &[u64]) -> bool {
    if guild.authorized_user_ids.is_empty() && guild.authorized_role_ids.is_empty() {
        return true;
    }
    guild.authorized_user_ids.contains(&user_id)
        || role_ids
            .iter()
            .any(|role| guild.authorized_role_ids.contains(role))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorization_is_open_only_when_both_identity_lists_are_empty() {
        let mut config = super::super::tests::guild();
        assert!(identity_is_authorized(&config, 10, &[]));
        config.authorized_user_ids.insert(11);
        assert!(!identity_is_authorized(&config, 10, &[]));
        assert!(identity_is_authorized(&config, 11, &[]));
        config.authorized_role_ids.insert(22);
        assert!(identity_is_authorized(&config, 10, &[22]));
    }
}
