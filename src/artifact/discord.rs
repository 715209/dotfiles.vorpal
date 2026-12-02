use anyhow::{bail, Result};
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::X8664Linux,
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Discord;

impl Discord {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "discord";
        let version = "1.0.172";
        if context.get_system() != X8664Linux {
            bail!("Unsupported system for {name} artifact");
        }

        let source_path =
            format!("https://dl.discordapp.net/apps/linux/{version}/{name}-{version}.tar.gz");
        let source = ArtifactSource::new(name, &source_path).build();
        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT/lib/{name}\"
            cp -pr ./source/{name}/Discord/. \"$VORPAL_OUTPUT/lib/{name}/\"",
        };
        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];

        Artifact::new(name, steps, vec![X8664Linux])
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
