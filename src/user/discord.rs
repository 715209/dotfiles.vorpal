use crate::user::gui_app;
use anyhow::Result;
use vorpal_artifacts::artifact::discord::Discord as DiscordArtifact;
use vorpal_sdk::{api::artifact::ArtifactSystem::X8664Linux, context::ConfigContext};

pub async fn build(context: &mut ConfigContext) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let app = DiscordArtifact::new().build(context).await?;
    gui_app::GuiApp {
        name: "discord",
        command: "discord",
        app,
        binary: "discord",
        icon: "discord.png",
        desktop_name: "Discord",
        categories: "Network;InstantMessaging;",
        systems: vec![X8664Linux],
    }
    .build(context)
    .await
}
