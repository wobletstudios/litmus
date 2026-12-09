use crate::cloud::Target;
use crate::project::Project;
use crate::standalone::Standalone;
use serde::Deserialize;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const FILE: &str = "litmus.toml";

#[derive(Deserialize, Default, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    cloud: Option<Target>,
    standalone: Option<Standalone>,
    #[serde(default)]
    project: Project,
}

impl Config {
    pub fn read(project_dir: &Path) -> Result<Config, String> {
        match fs::read_to_string(project_dir.join(FILE)) {
            Ok(text) => Config::parse(&text),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),
            Err(error) => Err(format!("couldn't read {FILE}: {error}")),
        }
    }

    fn parse(text: &str) -> Result<Config, String> {
        let config: Config = toml::from_str(text).map_err(|error| format!("couldn't read {FILE}: {error}"))?;

        if let Some(standalone) = &config.standalone {
            standalone
                .check()
                .map_err(|problem| format!("{FILE} has a [standalone] table that doesn't add up: {problem}"))?;
        }

        config
            .project
            .check()
            .map_err(|problem| format!("{FILE} has a [project] table that doesn't add up: {problem}"))?;

        Ok(config)
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn cloud(self) -> Result<Target, String> {
        self.cloud.ok_or_else(|| {
            format!(
                "{FILE} names no place for a cloud run; \
                 it needs a [cloud] table with the experience as `universe` and its place as `place`"
            )
        })
    }

    pub fn standalone(self) -> Result<Standalone, String> {
        self.standalone.ok_or_else(|| {
            format!(
                "{FILE} names no command to run the tests with; it needs a [standalone] table with \
                 the command that runs a Luau file as `run`, the folder of litmus's lib as `lib`, \
                 and where to look for .spec files as `specs`"
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const STANDALONE: &str = "[standalone]\nrun = [\"lune\", \"run\"]\nlib = \"lib\"\nspecs = [\"tests\"]\n";

    #[test]
    fn reads_where_a_cloud_run_happens() {
        let config = Config::parse("[cloud]\nuniverse = 11\nplace = 22\n").unwrap();

        assert_eq!(
            config.cloud(),
            Ok(Target {
                universe: 11,
                place: 22,
                build: None,
            })
        );
    }

    #[test]
    fn reads_the_place_file_a_cloud_run_uploads() {
        let config = Config::parse("[cloud]\nuniverse = 11\nplace = 22\nbuild = \"build.rbxl\"\n").unwrap();

        assert_eq!(config.cloud().unwrap().build, Some(PathBuf::from("build.rbxl")));
    }

    #[test]
    fn a_project_without_the_file_has_no_place_for_a_cloud_run() {
        let nowhere = Path::new("a folder that doesn't exist");

        assert_eq!(Config::read(nowhere), Ok(Config::default()));
        assert!(Config::default().cloud().unwrap_err().contains("[cloud]"));
        assert!(Config::parse("").unwrap().cloud().is_err());
    }

    #[test]
    fn refuses_a_place_it_could_not_run_in() {
        assert!(Config::parse("[cloud]\nuniverse = 11\n").is_err());
        assert!(Config::parse("[cloud]\nuniverse = \"eleven\"\nplace = 22\n").is_err());
        assert!(Config::parse("[cloud]\nuniverse = -11\nplace = 22\n").is_err());
    }

    #[test]
    fn refuses_a_name_it_does_not_know() {
        assert!(Config::parse("[cloud]\nuniverse = 11\nplace = 22\nplaec = 33\n").is_err());
        assert!(Config::parse("[clowd]\nuniverse = 11\nplace = 22\n").is_err());
        assert!(Config::parse(&format!("{STANDALONE}adaptor = \"adapter.luau\"\n")).is_err());
    }

    #[test]
    fn reads_the_commands_that_describe_and_build_the_place() {
        let config = Config::parse(
            "[project]\nsourcemap = [\"rojo\", \"sourcemap\", \"place.project.json\"]\n\
             build = [\"rojo\", \"build\", \"place.project.json\", \"--output\"]\n",
        )
        .unwrap();

        assert_eq!(config.project().sourcemap, ["rojo", "sourcemap", "place.project.json"]);
        assert_eq!(config.project().build, ["rojo", "build", "place.project.json", "--output"]);
    }

    #[test]
    fn describes_and_builds_the_place_with_tether_unless_told_otherwise() {
        let only_sourcemap = Config::parse("[project]\nsourcemap = [\"argon\", \"sourcemap\"]\n").unwrap();

        assert_eq!(Config::default().project().sourcemap, ["tether", "sourcemap"]);
        assert_eq!(Config::parse("").unwrap().project().build, ["tether", "build", "--output"]);
        assert_eq!(only_sourcemap.project().sourcemap, ["argon", "sourcemap"]);
        assert_eq!(only_sourcemap.project().build, ["tether", "build", "--output"]);
    }

    #[test]
    fn refuses_a_project_command_it_could_not_run() {
        assert!(Config::parse("[project]\nsourcemap = []\n").is_err());
        assert!(Config::parse("[project]\nbuild = [\"\"]\n").is_err());
        assert!(Config::parse("[project]\nsourcemap = \"tether sourcemap\"\n").is_err());
        assert!(Config::parse("[project]\nproject = \"place.project.json\"\n").is_err());
        assert!(Config::parse("[rojo]\nproject = \"place.project.json\"\n").is_err());

        let problem = Config::parse("[project]\nbuild = []\n").unwrap_err();
        assert!(problem.contains("`build`"), "{problem}");
    }

    #[test]
    fn reads_the_command_that_runs_the_tests() {
        let config = Config::parse(STANDALONE).unwrap();

        assert_eq!(
            config.standalone(),
            Ok(Standalone {
                run: vec!["lune".to_owned(), "run".to_owned()],
                lib: "lib".to_owned(),
                specs: vec!["tests".to_owned()],
                adapter: None,
                flags: vec![],
                specs_at_once: None,
            })
        );
    }

    #[test]
    fn reads_the_adapter_and_the_flags_a_project_adds() {
        let text = format!("{STANDALONE}adapter = \"tools/adapter.luau\"\nflags = [\"coverage\"]\n");
        let standalone = Config::parse(&text).unwrap().standalone().unwrap();

        assert_eq!(standalone.adapter, Some("tools/adapter.luau".to_owned()));
        assert_eq!(standalone.flags, ["coverage"]);
    }

    #[test]
    fn reads_how_many_specs_may_run_at_once() {
        let text = format!("{STANDALONE}specs_at_once = 2\n");
        assert_eq!(Config::parse(&text).unwrap().standalone().unwrap().specs_at_once, Some(2));

        let problem = Config::parse(&format!("{STANDALONE}specs_at_once = 0\n")).unwrap_err();
        assert!(problem.contains("specs_at_once"), "{problem}");
    }

    #[test]
    fn a_project_without_the_table_has_no_command_to_run() {
        assert!(Config::default().standalone().unwrap_err().contains("[standalone]"));
        assert!(Config::parse("[cloud]\nuniverse = 11\nplace = 22\n").unwrap().standalone().is_err());
    }

    #[test]
    fn refuses_a_command_it_could_not_run() {
        assert!(Config::parse("[standalone]\nlib = \"lib\"\nspecs = [\"tests\"]\n").is_err());
        assert!(Config::parse("[standalone]\nrun = []\nlib = \"lib\"\nspecs = [\"tests\"]\n").is_err());
        assert!(Config::parse("[standalone]\nrun = \"lune run\"\nlib = \"lib\"\nspecs = [\"tests\"]\n").is_err());

        let problem = Config::parse(&format!("{STANDALONE}flags = [\"cloud\"]\n")).unwrap_err();
        assert!(problem.contains("[standalone]") && problem.contains("\"cloud\""), "{problem}");
    }
}
