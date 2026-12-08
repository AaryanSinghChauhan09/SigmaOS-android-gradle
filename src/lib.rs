#![forbid(unsafe_code)]
//! SigmaOS-android-gradle: Android Gradle build model.
//!
//! Real implementation: tasks, dependencies, validation.
//! Replaces the 31-line stub.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub type_: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub id: String,
    pub task_id: String,
    pub library: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AndroidGradleError {
    EmptyTaskName,
    DuplicateTask(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for AndroidGradleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyTaskName => write!(f, "task name must not be empty"),
            Self::DuplicateTask(id) => write!(f, "duplicate task {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for AndroidGradleError {}

pub struct AndroidGradle {
    pub name: String,
    tasks: BTreeMap<String, Task>,
    dependencies: BTreeMap<String, Dependency>,
}

impl AndroidGradle {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            tasks: BTreeMap::new(),
            dependencies: BTreeMap::new(),
        }
    }

    pub fn add_task(&mut self, t: Task) -> Result<(), AndroidGradleError> {
        if t.name.trim().is_empty() {
            return Err(AndroidGradleError::EmptyTaskName);
        }
        let id = t.id.clone();
        if self.tasks.contains_key(&id) {
            return Err(AndroidGradleError::DuplicateTask(id.clone()));
        }
        self.tasks.insert(id, t);
        Ok(())
    }

    pub fn task_count(&self) -> usize {
        self.tasks.len()
    }

    pub fn get_task(&self, id: &str) -> Option<&Task> {
        self.tasks.get(id)
    }

    pub fn add_dependency(&mut self, d: Dependency) {
        self.dependencies.insert(d.id.clone(), d);
    }

    pub fn get_dependency(&self, id: &str) -> Option<&Dependency> {
        self.dependencies.get(id)
    }
    /// Iterate all task entries in id-sorted order.
    pub fn task_items(&self) -> impl Iterator<Item = &Task> {
        self.tasks.values()
    }
    /// Iterate all dependency entries in id-sorted order.
    pub fn dependency_items(&self) -> impl Iterator<Item = &Dependency> {
        self.dependencies.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.tasks.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.type_)].join("\t")
            ));
        }
        for e in self.dependencies.values() {
            out.push_str(&format!(
                "T1\t{}\n",
                [flat(&e.id), flat(&e.task_id), flat(&e.library)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, AndroidGradleError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(AndroidGradleError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || AndroidGradleError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_task(Task {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        type_: v[2].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                ["T1", rest @ ..] if rest.len() == 3 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_dependency(Dependency {
                        id: v[0].to_string(),
                        task_id: v[1].to_string(),
                        library: v[2].to_string(),
                    });
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let a = AndroidGradle::new("AndroidGradle");
        assert_eq!(a.name, "AndroidGradle");
        assert_eq!(a.task_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut a = AndroidGradle::new("AndroidGradle");
        let task = Task {
            id: "t1".into(),
            name: "build".into(),
            type_: "build".into(),
        };
        a.add_task(task).unwrap();
        assert_eq!(a.task_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut a = AndroidGradle::new("AndroidGradle");
        let task = Task {
            id: "x".into(),
            name: "".into(),
            type_: "x".into(),
        };
        assert!(a.add_task(task).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut a = AndroidGradle::new("AndroidGradle");
        let task = Task {
            id: "x".into(),
            name: "X".into(),
            type_: "x".into(),
        };
        a.add_task(task).unwrap();
        let task2 = Task {
            id: "x".into(),
            name: "X".into(),
            type_: "x".into(),
        };
        assert!(a.add_task(task2).is_err());
    }
}
