use crate::user::{discord, firefox, vscode};
use anyhow::Result;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    context::ConfigContext,
};

#[derive(Clone, Copy)]
enum GuiApplication {
    Firefox,
    Vscode,
    Discord,
}

fn gui_applications_for_system(
    system: vorpal_sdk::api::artifact::ArtifactSystem,
) -> &'static [GuiApplication] {
    const LINUX: [GuiApplication; 2] = [GuiApplication::Firefox, GuiApplication::Vscode];
    const X86_64_LINUX: [GuiApplication; 3] = [
        GuiApplication::Firefox,
        GuiApplication::Vscode,
        GuiApplication::Discord,
    ];

    match system {
        Aarch64Linux => &LINUX,
        X8664Linux => &X86_64_LINUX,
        Aarch64Darwin | X8664Darwin => &[],
        _ => &[],
    }
}

pub async fn build(context: &mut ConfigContext) -> Result<(Vec<String>, Vec<(String, String)>)> {
    let mut artifacts = Vec::new();
    let mut symlinks = Vec::new();

    for application in gui_applications_for_system(context.get_system()) {
        let built = match application {
            GuiApplication::Firefox => firefox::build(context).await?,
            GuiApplication::Vscode => vscode::build(context).await?,
            GuiApplication::Discord => discord::build(context).await?,
        };
        artifacts.extend(built.0);
        symlinks.extend(built.1);
    }

    Ok((artifacts, symlinks))
}

#[cfg(test)]
mod tests {
    use super::gui_applications_for_system;
    use vorpal_sdk::api::artifact::ArtifactSystem::{Aarch64Darwin, X8664Darwin};

    #[test]
    fn gui_artifacts_are_skipped_on_darwin() {
        assert!(gui_applications_for_system(Aarch64Darwin).is_empty());
        assert!(gui_applications_for_system(X8664Darwin).is_empty());
    }
}
