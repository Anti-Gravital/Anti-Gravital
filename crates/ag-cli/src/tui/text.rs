//! Every user-facing string of the interactive interface.
//!
//! Strings live in one module so that a later RFC can add a second language
//! without touching screen logic (RFC-0018, decision on interface language).

pub(crate) const PRODUCT: &str = "Anti-Gravital";
pub(crate) const NEW_PROJECT: &str = "New project";
pub(crate) const CONFIGURE_PROJECT: &str = "Configure project";

pub(crate) const HOME_TITLE: &str = "Home";
pub(crate) const HOME_IN_PROJECT: &str = "Project detected. What would you like to do?";
pub(crate) const HOME_OUTSIDE_PROJECT: &str = "No project detected. What would you like to do?";
pub(crate) const KEYS_HOME: &str =
    "Up/Down: select    Enter: run command    i/d: dashboard    Esc/q: close";

pub(crate) const STEP_NAME: &str = "Name";
pub(crate) const STEP_TEMPLATE: &str = "Template";
pub(crate) const STEP_REVIEW: &str = "Review";

pub(crate) const NAME_LABEL: &str = "Project name";
pub(crate) const NAME_HINT: &str =
    "Letters, numbers, hyphens and underscores. It is also the directory name.";
pub(crate) const ERROR_PREFIX: &str = "Error: ";
pub(crate) const NAME_TAKEN: &str = "a file or directory with this name already exists here";

pub(crate) const TEMPLATE_LABEL: &str = "Choose a starting template";
pub(crate) const TEMPLATE_POSITION: &str = "Template";
pub(crate) const TEMPLATE_MORE_ABOVE: &str = "more above";
pub(crate) const TEMPLATE_MORE_BELOW: &str = "more below";
pub(crate) const TEMPLATE_FILES_PENDING: &str =
    "(files are defined by the template; not embedded in this build)";
pub(crate) const FILES_LABEL: &str = "Files it creates";

pub(crate) const REVIEW_LABEL: &str = "Review before creating";
pub(crate) const REVIEW_DIRECTORY: &str = "Directory";
pub(crate) const REVIEW_TEMPLATE: &str = "Template";
pub(crate) const REVIEW_EXTERNAL: &str = "External requirements";
pub(crate) const REVIEW_FILES: &str = "Files to be created";
pub(crate) const REVIEW_COMMAND: &str = "Equivalent command";
pub(crate) const REVIEW_NOTHING_WRITTEN: &str = "Nothing has been written yet.";

pub(crate) const KEYS_NAME: &str = "Enter: continue    Esc: cancel";
pub(crate) const KEYS_TEMPLATE: &str =
    "Up/Down: select    Enter: continue    Esc: back    q: cancel";
pub(crate) const KEYS_REVIEW: &str = "Enter: create project    Esc: back    q: cancel";

pub(crate) const STEP_FIELDS: &str = "Fields";
pub(crate) const CONFIG_REVIEW_LABEL: &str = "Changes to write to config.toml";
pub(crate) const KEYS_CONFIG_FIELDS: &str =
    "Up/Down: select    Enter: edit    r: review    Esc/q: cancel";
pub(crate) const KEYS_CONFIG_EDIT: &str = "Type: replace value    Enter: apply    Esc: cancel";
pub(crate) const KEYS_CONFIG_REVIEW: &str = "Enter: save    Esc: back to fields    q: cancel";

pub(crate) const ABORTED: &str = "Cancelled. Nothing was written.";
pub(crate) const EQUIVALENT_COMMAND: &str = "Equivalent non-interactive command:";

pub(crate) const LINE_NAME_PROMPT: &str = "Project name: ";
pub(crate) const LINE_TEMPLATE_PROMPT: &str = "Template number [1]: ";
pub(crate) const LINE_TEMPLATE_INVALID: &str = "Enter a number from the list.";
pub(crate) const LINE_CONFIRM_PROMPT: &str = "Create this project? [Y/n]: ";

// Dashboard (read-only snapshot + launcher). All user-facing strings live here
// so a later RFC can add a second language without touching screen logic.

pub(crate) const DASHBOARD_TITLE: &str = "Dashboard";
pub(crate) const DASH_STATUS_TITLE: &str = "STATUS";
pub(crate) const DASH_CONFIG_TITLE: &str = "CONFIGURATION (read-only)";
pub(crate) const DASH_ACTIONS_TITLE: &str = "ACTIONS";
pub(crate) const DASH_HELP_TITLE: &str = "HELP";
pub(crate) const DASH_UNKNOWN_VALUE: &str = "--";

// Honest state: no PID mechanism exists, so RUNNING is never claimed.
pub(crate) const STATE_GLYPH_DETECTED: &str = "o";
pub(crate) const STATE_DETECTED: &str = "DETECTED";
pub(crate) const STATE_GLYPH_NO_PROJECT: &str = ".";
pub(crate) const STATE_NO_PROJECT: &str = "NO PROJECT";
pub(crate) const STATUS_DETECTED_HINT: &str = "Project detected. No running instance verified.";
pub(crate) const STATUS_NO_PROJECT_HINT: &str = "No project detected in this directory.";
pub(crate) const ACTION_PRIMARY: &str = "Action: [Enter] Continue development  <-- PRINCIPAL";

// Masking markers for the read-only configuration panel (SEN-01).
pub(crate) const CONFIG_MASK_FILE: &str = "<file>";
pub(crate) const CONFIG_MASK_UNSET: &str = "<unset>";
pub(crate) const CONFIG_MASK_HIDDEN: &str = "<hidden>";
pub(crate) const CONFIG_MASK_REDACTED: &str = "<redacted>";
pub(crate) const CONFIG_LIST_PREFIX: &str = "<list:";
pub(crate) const CONFIG_LIST_SUFFIX: &str = ">";
pub(crate) const CONFIG_READ_ONLY_NOTICE: &str =
    "This panel is read-only. No configuration was changed.";
pub(crate) const PROGRESS_CONFIG_LABEL: &str = "config view";

// Real actions: literal commands with no quoted spaces (split_whitespace).
pub(crate) const ACTION_DEVELOP: &str = "Continue development";
pub(crate) const ACTION_DEVELOP_HINT: &str = "Run with hot reload";
pub(crate) const ACTION_GENERATE: &str = "Generate artifacts";
pub(crate) const ACTION_GENERATE_HINT: &str = "Rust, SQL, TS, OpenAPI";
pub(crate) const ACTION_SCHEMA_LINT: &str = "Lint the DSL schema";
pub(crate) const ACTION_SCHEMA_LINT_HINT: &str = "Read-only, JSON 0.2.0";
pub(crate) const ACTION_WORKERS: &str = "List declared workers";
pub(crate) const ACTION_WORKERS_HINT: &str = "From schema.ag, JSON 0.2.0";
pub(crate) const ACTION_DESCRIBE: &str = "Describe this project";
pub(crate) const ACTION_DESCRIBE_HINT: &str = "Read-only layout, JSON 0.2.0";
pub(crate) const ACTION_CONFIG_GET: &str = "Read bind configuration";
pub(crate) const ACTION_CONFIG_GET_HINT: &str = "Non-secret key, JSON 0.2.0";
pub(crate) const ACTION_DOMAINS: &str = "List attached domains";
pub(crate) const ACTION_DOMAINS_HINT: &str = "Local store, no JSON form";
pub(crate) const ACTION_ENV_CHECK: &str = "Check declared environment";
pub(crate) const ACTION_ENV_CHECK_HINT: &str = "Presence only, JSON 0.2.0";

// Planned capabilities: no command is emitted (deny by default).
pub(crate) const PLANNED_MARK: &str = "[PLANNED]";
pub(crate) const ACTION_CLUSTER: &str = "Deploy to a cluster";
pub(crate) const ACTION_CLUSTER_HINT: &str = "no cluster in this build";
pub(crate) const NOTICE_PLANNED_CLUSTER: &str =
    "Planned: cluster deploy is not available (no cluster is connected). No command was run.";
pub(crate) const ACTION_FUNCTIONS: &str = "Serverless functions";
pub(crate) const ACTION_FUNCTIONS_HINT: &str = "no ag functions command";
pub(crate) const NOTICE_PLANNED_FUNCTIONS: &str =
    "Planned: serverless functions are not implemented (no ag functions command). No command was run.";
pub(crate) const ACTION_PERSISTENCE: &str = "Persistent serverless state";
pub(crate) const ACTION_PERSISTENCE_HINT: &str = "excluded by RFC-0023";
pub(crate) const NOTICE_PLANNED_PERSISTENCE: &str =
    "Planned: persistent serverless state is excluded by RFC-0023. No command was run.";

pub(crate) const KEYS_DASH: &str =
    "j/k: move    Tab: panel    Enter: run    ?: help    Esc/q: back";
pub(crate) const HELP_SYMBOLS: &str =
    "o = project detected    . = no project    > = focused row    [PLANNED] = no command";
pub(crate) const HELP_READ_ONLY: &str =
    "CONFIGURATION is read-only: secrets, PEM paths and absolute paths are masked.";
pub(crate) const HELP_HONESTY: &str =
    "No deploy, cluster or persistent state is claimed. Planned actions run nothing.";
pub(crate) const NOTICE_PREFIX: &str = "Notice: ";
pub(crate) const TONE_GLYPH_OK: &str = "*";
pub(crate) const TONE_GLYPH_WARN: &str = "!";
pub(crate) const TONE_GLYPH_ERROR: &str = "!";
pub(crate) const TONE_GLYPH_IDLE: &str = ".";
pub(crate) const TONE_GLYPH_UNKNOWN: &str = "?";
pub(crate) const TONE_OK: &str = "OK";
pub(crate) const TONE_WARN: &str = "WARN";
pub(crate) const TONE_ERROR: &str = "ERROR";
pub(crate) const TONE_IDLE: &str = "IDLE";
pub(crate) const TONE_UNKNOWN: &str = "UNKNOWN";
