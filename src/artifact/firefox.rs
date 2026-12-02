use anyhow::{bail, Result};
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Linux, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct Firefox;

impl Firefox {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "firefox";
        let version = "161.0";
        let source_arch = match context.get_system() {
            Aarch64Linux => "linux-aarch64",
            X8664Linux => "linux-x86_64",
            _ => bail!("Unsupported system for {name} artifact"),
        };
        let source_path = format!(
            "https://download-installer.cdn.mozilla.net/pub/firefox/releases/{version}/{source_arch}/en-US/{name}-{version}.tar.xz"
        );
        let source = ArtifactSource::new(name, &source_path).build();

        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT/lib/{name}\"
            cp -pr ./source/{name}/firefox/. \"$VORPAL_OUTPUT/lib/{name}/\"",
        };
        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Linux, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
