use serde::Deserialize;
use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Project {
    #[serde(default = "sourcemap_with_tether")]
    pub sourcemap: Vec<String>,

    #[serde(default = "build_with_tether")]
    pub build: Vec<String>,
}

fn sourcemap_with_tether() -> Vec<String> {
    vec!["tether".to_owned(), "sourcemap".to_owned()]
}

fn build_with_tether() -> Vec<String> {
    vec!["tether".to_owned(), "build".to_owned(), "--output".to_owned()]
}

impl Default for Project {
    fn default() -> Project {
        Project {
            sourcemap: sourcemap_with_tether(),
            build: build_with_tether(),
        }
    }
}

impl Project {
    pub fn check(&self) -> Result<(), String> {
        for (name, command) in [("sourcemap", &self.sourcemap), ("build", &self.build)] {
            if command.first().is_none_or(String::is_empty) {
                return Err(format!("`{name}` has to start with the command to run, as in [\"tether\", \"{name}\"]"));
            }
        }

        Ok(())
    }

    pub fn sourcemap(&self, project_dir: &Path) -> Result<Vec<u8>, String> {
        run(project_dir, &self.sourcemap, None)
    }

    pub fn build(&self, project_dir: &Path, output: &Path) -> Result<(), String> {
        run(project_dir, &self.build, Some(output.as_os_str())).map(|_| ())
    }
}

fn run(project_dir: &Path, command: &[String], last: Option<&OsStr>) -> Result<Vec<u8>, String> {
    let program = &command[0];

    let output = Command::new(program)
        .args(&command[1..])
        .args(last)
        .current_dir(project_dir)
        .output()
        .map_err(|error| format!("couldn't run {program}: {error}"))?;

    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(format!("`{}` failed: {}", command.join(" "), reason.trim()));
    }

    Ok(output.stdout)
}
