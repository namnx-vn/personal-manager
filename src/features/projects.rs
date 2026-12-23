use crate::platform::process::{self, ProcessSpec};
use std::{path::PathBuf, process::Stdio};

const PROJECTS_FOLDER: &str = r"F:\Projects";

pub(crate) trait ProjectsPort {
    fn list_projects(&self) -> Result<Vec<ProjectFolder>, String>;
    fn open_project(&self, path: &std::path::Path, editor: ProjectEditor) -> Result<(), String>;
}

pub(crate) struct ProjectFolder {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
}

#[derive(Clone, Copy)]
pub(crate) enum ProjectEditor {
    Explorer,
    VsCode,
}

#[derive(Default)]
pub(crate) struct ProjectsFolderOpener;

impl ProjectsPort for ProjectsFolderOpener {
    fn list_projects(&self) -> Result<Vec<ProjectFolder>, String> {
        let mut projects = std::fs::read_dir(PROJECTS_FOLDER)
            .map_err(|error| format!("Could not read Projects folder: {error}"))?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                entry
                    .file_type()
                    .ok()
                    .filter(|kind| kind.is_dir())
                    .map(|_| ProjectFolder {
                        name: entry.file_name().to_string_lossy().into_owned(),
                        path: entry.path(),
                    })
            })
            .collect::<Vec<_>>();
        projects.sort_by_key(|project| project.name.to_lowercase());
        Ok(projects)
    }

    fn open_project(&self, path: &std::path::Path, editor: ProjectEditor) -> Result<(), String> {
        let executable = match editor {
            ProjectEditor::Explorer => "explorer.exe",
            ProjectEditor::VsCode => "code",
        };
        process::spawn(
            ProcessSpec::new(executable).args([path.as_os_str()]),
            Stdio::null(),
            Stdio::null(),
            Stdio::null(),
        )
        .map(|_| ())
        .map_err(|error| format!("Could not open project folder: {error}"))
    }
}
