use anyhow::Result;
use indoc::formatdoc;
use vorpal_sdk::{
    api::artifact::ArtifactSystem::{Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux},
    artifact::{step, Artifact, ArtifactSource},
    context::ConfigContext,
};

#[derive(Default)]
pub struct NvimTreesitter;

impl NvimTreesitter {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self, context: &mut ConfigContext) -> Result<String> {
        let name = "nvim-treesitter";
        let version = "0.10.0";
        let source_path = format!(
            "https://github.com/nvim-treesitter/{name}/archive/refs/tags/v{version}.tar.gz"
        );
        let source = ArtifactSource::new(name, &source_path).build();
        let step_script = formatdoc! {"
            mkdir -pv \"$VORPAL_OUTPUT\"
            cp -pr ./source/{name}/{name}-{version}/. \"$VORPAL_OUTPUT\"",
        };
        let steps = vec![step::shell(context, &[], &[], step_script, &[]).await?];
        let systems = vec![Aarch64Darwin, Aarch64Linux, X8664Darwin, X8664Linux];

        Artifact::new(name, steps, systems)
            .with_aliases(vec![format!("{name}:v{version}")])
            .with_sources(vec![source])
            .build(context)
            .await
    }
}
