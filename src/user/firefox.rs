use crate::user::gui_app;
use anyhow::Result;
use vorpal_artifacts::artifact::firefox::Firefox as FirefoxArtifact;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    context::ConfigContext,
};

pub async fn build(context: &mut ConfigContext) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let app = FirefoxArtifact::new().build(context).await?;
    gui_app::GuiApp {
        name: "firefox",
        command: "firefox",
        app,
        binary: "firefox",
        icon: "browser/chrome/icons/default/default128.png",
        desktop_name: "Firefox",
        categories: "Network;WebBrowser;",
        systems: vec![Aarch64Linux, X8664Linux],
    }
    .build(context)
    .await
}
