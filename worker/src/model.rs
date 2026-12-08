use serde::{Deserialize, Serialize};

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceLanguage {
    Cobol,
    Delphi,
}

impl SourceLanguage {
    pub const ALL: [SourceLanguage; 2] = [Self::Cobol, Self::Delphi];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cobol => "cobol",
            Self::Delphi => "delphi",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "cobol" => Some(Self::Cobol),
            "delphi" | "pascal" => Some(Self::Delphi),
            _ => None,
        }
    }
}

#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    #[default]
    Logger,
    Stdout,
}

impl DisplayMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Logger => "logger",
            Self::Stdout => "stdout",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "logger" | "log" => Some(Self::Logger),
            "stdout" => Some(Self::Stdout),
            _ => None,
        }
    }

    pub fn from_column(value: Option<&str>) -> Self {
        value.and_then(Self::parse).unwrap_or_default()
    }

    pub fn cache_suffix(self) -> &'static str {
        match self {
            Self::Logger => "",
            Self::Stdout => "|stdout",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetLanguage {
    Java,
    Node,
    Python,
    Go,
    Rust,
}

impl TargetLanguage {
    pub const ALL: [TargetLanguage; 5] =
        [Self::Java, Self::Node, Self::Python, Self::Go, Self::Rust];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Java => "java",
            Self::Node => "node",
            Self::Python => "python",
            Self::Go => "go",
            Self::Rust => "rust",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "java" => Some(Self::Java),
            "node" | "nodejs" | "javascript" | "js" => Some(Self::Node),
            "python" | "py" => Some(Self::Python),
            "go" | "golang" => Some(Self::Go),
            "rust" | "rs" => Some(Self::Rust),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum JobStatus {
    Queued,
    Running,
    Done,
    Failed,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "running" => Self::Running,
            "done" => Self::Done,
            "failed" => Self::Failed,
            _ => Self::Queued,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
    Blocking,
}

impl Severity {
    pub fn is_blocking(self) -> bool {
        self == Self::Blocking
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhasesMs {
    pub lex: u64,
    pub parse: u64,
    pub transform: u64,
    pub generate: u64,
    pub report: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobMetrics {
    pub total_ms: u64,
    pub phases_ms: PhasesMs,
    pub lines_in: u64,
    pub lines_out: u64,
    pub statements: u64,
    pub statements_translated: u64,
    pub rules_applied: u64,
    pub warnings: u64,
    #[serde(default)]
    pub blocking: u64,
    pub coverage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleUsage {
    pub id: String,
    pub title: String,
    pub count: u64,
    pub lines: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Warning {
    pub line: u64,
    pub code: String,
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub rules_applied: Vec<RuleUsage>,
    pub warnings: Vec<Warning>,
    pub summary: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobResult {
    pub engine_version: String,
    pub file_name: String,
    pub code: String,
    pub report: Report,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedResult {
    pub result: JobResult,
    pub metrics: JobMetrics,
}

#[derive(Debug, Clone)]
pub struct Job {
    pub id: String,
    pub status: JobStatus,
    pub source_language: String,
    pub target_language: String,
    pub file_name: Option<String>,
    pub source_code: String,
    pub display: DisplayMode,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileReport {
    pub path: String,
    pub output: Vec<String>,
    pub statements: u64,
    pub statements_translated: u64,
    pub coverage: f64,
    pub rules_applied: Vec<RuleUsage>,
    pub warnings: Vec<Warning>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectWarning {
    pub path: String,
    pub line: u64,
    pub code: String,
    pub severity: Severity,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphNode {
    pub id: String,
    pub path: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphEdge {
    pub from: String,
    pub to: String,
    pub kind: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Graph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectReport {
    pub per_file: Vec<FileReport>,
    pub rules_applied: Vec<RuleUsage>,
    pub warnings: Vec<ProjectWarning>,
    pub graph: Graph,
    pub ignored: Vec<String>,
    pub summary: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectResult {
    pub engine_version: String,
    pub files: Vec<ProjectFile>,
    pub entrypoint: String,
    pub report: ProjectReport,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMetrics {
    pub total_ms: u64,
    pub files: u64,
    pub lines_in: u64,
    pub lines_out: u64,
    pub statements: u64,
    pub statements_translated: u64,
    pub rules_applied: u64,
    pub warnings: u64,
    #[serde(default)]
    pub blocking: u64,
    pub coverage: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedProject {
    pub result: ProjectResult,
    pub metrics: ProjectMetrics,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectEntry {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ignored: bool,
}

#[derive(Debug, Clone)]
pub struct ProjectJob {
    pub id: String,
    pub status: JobStatus,
    pub source_language: String,
    pub target_language: String,
    pub project_name: String,
    pub files_json: String,
    pub display: DisplayMode,
}
