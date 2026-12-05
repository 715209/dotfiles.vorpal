use crate::user::gui_app;
use anyhow::Result;
use vorpal_artifacts::artifact::vscode::Vscode as VscodeArtifact;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    context::ConfigContext,
};

pub async fn build(context: &mut ConfigContext) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let app = VscodeArtifact::new().build(context).await?;
    gui_app::GuiApp {
        name: "vscode",
        command: "code",
        app,
        binary: "code",
        icon: "resources/app/resources/linux/code.png",
        desktop_name: "Visual Studio Code",
        categories: "Development;IDE;",
        systems: vec![Aarch64Linux, X8664Linux],
    }
    .build(context)
    .await
}
