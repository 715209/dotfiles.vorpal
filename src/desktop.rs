use crate::user;
use anyhow::Result;
use vorpal_sdk::{api::artifact::ArtifactSystem, context::ConfigContext};

mod niri;

/// Superset of the `user` environment for machines running a graphical
/// session: everything `user` activates, plus the niri compositor, alacritty,
/// and the managed niri configuration.
///
/// The SDK's activation scripts share fixed names in `~/.vorpal/bin`, so two
/// environments cannot be active at once. Activate this *instead of* `user`;
/// re-running activation cleanly switches because it deactivates the previous
/// environment's symlinks first.
pub struct DesktopEnvironment {
    name: String,
    systems: Vec<ArtifactSystem>,
}

impl DesktopEnvironment {
    pub fn new(name: &str, systems: Vec<ArtifactSystem>) -> Self {
        Self {
            name: name.to_string(),
            systems,
        }
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let (mut artifacts, mut symlinks) = user::components(context, self.systems.clone()).await?;
        let niri = niri::build(context, self.systems.clone()).await?;

        artifacts.extend(niri.0);
        symlinks.extend(niri.1);

        // Artifact fontconfig (used by niri/pango/alacritty via RPATH) does not
        // know where NixOS fonts live; point it at the host configuration.
        let environments = vec!["FONTCONFIG_FILE=/etc/fonts/fonts.conf".to_string()];

        user::finalize(
            &self.name,
            self.systems,
            artifacts,
            symlinks,
            environments,
            context,
        )
        .await
    }
}
