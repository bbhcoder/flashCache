/// Context holds session state for a client connection
#[derive(Debug, Default, Clone)]
pub struct Context {
    /// Currently authenticated user
    pub username: Option<String>,
    /// Current selected project (namespace)
    pub project: Option<String>,
}

impl Context {
    pub fn new() -> Self {
        Self {
            username: None,
            project: None,
        }
    }

    pub fn login(&mut self, username: String) {
        self.username = Some(username);
    }

    pub fn set_project(&mut self, project: String) {
        self.project = Some(project);
    }

    /// Wraps a key with the current project namespace
    pub fn wrap_key(&self, key: &str) -> String {
        match &self.project {
            Some(p) => format!("{}:{}", p, key),
            None => key.to_string(),
        }
    }

    /// Wraps a group name with the current project namespace
    pub fn wrap_group(&self, group: &str) -> String {
        match &self.project {
            Some(p) => format!("{}:{}", p, group),
            None => group.to_string(),
        }
    }
}