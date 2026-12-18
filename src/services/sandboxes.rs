//! Sandboxes service for Appwrite SDK

use crate::client::Client;
use crate::input_file::InputFile;
use reqwest::Method;
use serde_json::json;
use std::collections::HashMap;

/// The Sandboxes service allows you to create isolated workspaces that run
/// commands and hold files.
#[derive(Debug, Clone)]
pub struct Sandboxes {
    client: Client,
}

impl Sandboxes {
    pub fn new(client: &Client) -> Self {
        Self {
            client: client.clone(),
        }
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List the sandboxes of the project. URLs are left out of the list; get a
    /// sandbox to read its URL.
    pub async fn list(
        &self,
        queries: Option<Vec<String>>,
        total: Option<bool>,
    ) -> crate::error::Result<crate::models::SandboxList> {
        let mut params = HashMap::new();
        if let Some(value) = queries {
            params.insert(
                "queries".to_string(),
                json!(value.into_iter().map(|s| s.into()).collect::<Vec<String>>()),
            );
        }
        if let Some(value) = total {
            params.insert("total".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/sandboxes".to_string();

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create an isolated sandbox and wait until it is ready. Every sandbox runs
    /// the same prepared image, with Node.js, Bun, Deno, Python, Go and Rust
    /// installed through mise, and the Appwrite CLI, git, gh and common build
    /// tools. Then run commands in it with create execution, manage its files, and
    /// start background processes and terminals. Variables are set in the
    /// environment of everything the sandbox runs. A sandbox is stopped after
    /// `idleTimeout` seconds without traffic: its files, including packages
    /// installed anywhere in it, are saved and the sandbox starts again on the
    /// next call that uses it. Running processes do not survive a stop.
    pub async fn create(
        &self,
        sandbox_id: impl Into<String>,
        specification: Option<&str>,
        timeout: Option<i64>,
        idle_timeout: Option<i64>,
        variables: Option<serde_json::Value>,
    ) -> crate::error::Result<crate::models::Sandbox> {
        let mut params = HashMap::new();
        params.insert("sandboxId".to_string(), json!(sandbox_id.into()));
        if let Some(value) = specification {
            params.insert("specification".to_string(), json!(value));
        }
        if let Some(value) = timeout {
            params.insert("timeout".to_string(), json!(value));
        }
        if let Some(value) = idle_timeout {
            params.insert("idleTimeout".to_string(), json!(value));
        }
        if let Some(value) = variables {
            params.insert("variables".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let path = "/sandboxes".to_string();

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a sandbox by its unique ID, including its current status and URL. A
    /// sandbox removed by its idle timeout is no longer found.
    pub async fn get(
        &self,
        sandbox_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::Sandbox> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a sandbox, running or stopped. Its URL and the URLs of its exposed
    /// ports stop working immediately, and its files are discarded: a stopped
    /// sandbox's saved files can no longer be started from.
    pub async fn delete(&self, sandbox_id: impl Into<String>) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Run a shell command in a sandbox and wait for it to exit. The command runs
    /// through `/bin/sh -c` in the workspace directory, with the sandbox's
    /// variables. One execution runs at a time per sandbox; for commands that
    /// should run alongside each other, keep running, or stream their output as it
    /// is written, start a process instead.
    pub async fn create_execution(
        &self,
        sandbox_id: impl Into<String>,
        command: impl Into<String>,
        timeout: Option<i64>,
    ) -> crate::error::Result<crate::models::SandboxExecution> {
        let mut params = HashMap::new();
        params.insert("command".to_string(), json!(command.into()));
        if let Some(value) = timeout {
            params.insert("timeout".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/executions"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the files and directories in a directory of a sandbox's workspace.
    pub async fn list_files(
        &self,
        sandbox_id: impl Into<String>,
        path: Option<&str>,
    ) -> crate::error::Result<crate::models::SandboxFileList> {
        let mut params = HashMap::new();
        if let Some(value) = path {
            params.insert("path".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/files"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Upload a file into a sandbox's workspace, creating its parent directories
    /// and replacing a file already at the path. Files are limited to 5 MB; for
    /// larger files, download them from inside the sandbox with an execution.
    pub async fn create_file(
        &self,
        sandbox_id: impl Into<String>,
        path: impl Into<String>,
        file: InputFile,
    ) -> crate::error::Result<crate::models::SandboxFile> {
        let mut params = HashMap::new();
        params.insert("path".to_string(), json!(path.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert(
            "content-type".to_string(),
            "multipart/form-data".to_string(),
        );
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/files"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .upload(
                Method::POST,
                &path,
                Some(api_headers),
                params,
                "file",
                file,
                None,
            )
            .await
    }

    /// Delete a file from a sandbox's workspace. A directory is deleted with
    /// everything in it.
    pub async fn delete_file(
        &self,
        sandbox_id: impl Into<String>,
        path: impl Into<String>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert("path".to_string(), json!(path.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/files"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Download a file from a sandbox's workspace. Files are limited to 50 MB; for
    /// larger files, upload them from inside the sandbox with an execution.
    pub async fn get_file_download(
        &self,
        sandbox_id: impl Into<String>,
        path: impl Into<String>,
    ) -> crate::error::Result<Vec<u8>> {
        let mut params = HashMap::new();
        params.insert("path".to_string(), json!(path.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "*/*".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/files/download"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call_bytes(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Create a new sandbox from the files of an existing one, and wait until it
    /// is ready. The fork starts with every file the source sandbox has at the
    /// moment of the call, including packages installed anywhere in it, and runs
    /// with the same size, timeouts and variables. From then on the two are
    /// independent: changes in one never reach the other. A running source keeps
    /// running: its files are saved first, which pauses new requests to it for a
    /// moment. A stopped source is forked from the files it saved when it stopped.
    /// Running processes are not copied, and the fork gets its own URL and preview
    /// URLs.
    pub async fn create_fork(
        &self,
        sandbox_id: impl Into<String>,
        fork_id: Option<&str>,
    ) -> crate::error::Result<crate::models::Sandbox> {
        let mut params = HashMap::new();
        if let Some(value) = fork_id {
            params.insert("forkId".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/forks"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// List a sandbox's ports: those something listens on, such as a dev server,
    /// and those exposed to the internet, each exposed one with its public URL.
    /// Nothing has to be declared: a server shows up as soon as it listens. A port
    /// is reachable from the internet only once it is exposed. Like an execution,
    /// this answers 409 while another execution runs.
    pub async fn list_ports(
        &self,
        sandbox_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SandboxPortList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/ports"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Expose a port of a sandbox to the internet, such as a dev server's. The
    /// port gets its own public URL, which anyone can open, and which reaches only
    /// this port. A sandbox's ports are closed until exposed. Nothing has to
    /// listen on the port yet, and the URL stays the same while the sandbox is
    /// stopped and started again. Delete the port to close it.
    pub async fn create_port(
        &self,
        sandbox_id: impl Into<String>,
        port: i64,
    ) -> crate::error::Result<crate::models::SandboxPort> {
        let mut params = HashMap::new();
        params.insert("port".to_string(), json!(port));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/ports"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Close an exposed port of a sandbox. Its URL stops working within seconds
    /// and is never handed out again: exposing the port again gives it a new URL.
    /// Whatever listens on the port keeps running inside the sandbox.
    pub async fn delete_port(
        &self,
        sandbox_id: impl Into<String>,
        port: i64,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/ports/{port}"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{port}", &Client::encode_path(&port.to_string()));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// List the processes of a sandbox, running and exited. A sandbox keeps up to
    /// 32: the oldest exited ones are dropped to make room for new ones.
    pub async fn list_processes(
        &self,
        sandbox_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SandboxProcessList> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Start a process in a sandbox that runs in the background, alongside
    /// executions and other processes: a dev server, a watcher, a long build. Read
    /// what it writes with get process output, send it input, and delete it to
    /// stop it.
    ///
    /// Set `pty` to run it on a terminal of `cols` by `rows`. Without a `command`,
    /// a terminal runs an interactive shell: type into it with create process
    /// input, draw its screen from get process output, and resize it with update
    /// process size.
    pub async fn create_process(
        &self,
        sandbox_id: impl Into<String>,
        command: Option<&str>,
        pty: Option<bool>,
        cols: Option<i64>,
        rows: Option<i64>,
    ) -> crate::error::Result<crate::models::SandboxProcess> {
        let mut params = HashMap::new();
        if let Some(value) = command {
            params.insert("command".to_string(), json!(value));
        }
        if let Some(value) = pty {
            params.insert("pty".to_string(), json!(value));
        }
        if let Some(value) = cols {
            params.insert("cols".to_string(), json!(value));
        }
        if let Some(value) = rows {
            params.insert("rows".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Get a process of a sandbox, including whether it is still running and its
    /// exit code once it has exited.
    pub async fn get_process(
        &self,
        sandbox_id: impl Into<String>,
        process_id: impl Into<String>,
    ) -> crate::error::Result<crate::models::SandboxProcess> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let process_id = process_id.into();
        if process_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"processId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes/{processId}"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{processId}", &Client::encode_path(&process_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Delete a process from a sandbox. A running process is killed first,
    /// together with everything it started. Its output can no longer be read
    /// afterwards.
    pub async fn delete_process(
        &self,
        sandbox_id: impl Into<String>,
        process_id: impl Into<String>,
    ) -> crate::error::Result<()> {
        let params = HashMap::new();
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let process_id = process_id.into();
        if process_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"processId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes/{processId}"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{processId}", &Client::encode_path(&process_id));

        self.client
            .call(Method::DELETE, &path, Some(api_headers), Some(params))
            .await
    }

    /// Send input to a running process: written to its stdin, or typed into its
    /// terminal, where control characters such as `\u0003` for Ctrl+C reach it as
    /// keystrokes. Include the newline to submit a line.
    pub async fn create_process_input(
        &self,
        sandbox_id: impl Into<String>,
        process_id: impl Into<String>,
        data: impl Into<String>,
    ) -> crate::error::Result<()> {
        let mut params = HashMap::new();
        params.insert("data".to_string(), json!(data.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let process_id = process_id.into();
        if process_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"processId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes/{processId}/input"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{processId}", &Client::encode_path(&process_id));

        self.client
            .call(Method::POST, &path, Some(api_headers), Some(params))
            .await
    }

    /// Read what a process has written since `offset`, stdout and stderr together
    /// in the order written. With `wait`, the request waits up to that many
    /// seconds for output when there is none yet, so calling it in a loop from
    /// `nextOffset` streams the output as it is written. Once `running` is false
    /// and `data` is empty, everything has been read.
    pub async fn get_process_output(
        &self,
        sandbox_id: impl Into<String>,
        process_id: impl Into<String>,
        offset: Option<i64>,
        wait: Option<i64>,
    ) -> crate::error::Result<crate::models::SandboxProcessOutput> {
        let mut params = HashMap::new();
        if let Some(value) = offset {
            params.insert("offset".to_string(), json!(value));
        }
        if let Some(value) = wait {
            params.insert("wait".to_string(), json!(value));
        }
        let mut api_headers = HashMap::new();
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let process_id = process_id.into();
        if process_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"processId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes/{processId}/output"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{processId}", &Client::encode_path(&process_id));

        self.client
            .call(Method::GET, &path, Some(api_headers), Some(params))
            .await
    }

    /// Resize the terminal of a running process, for example when the window
    /// showing it is resized. Programs running on it are told of the new size.
    pub async fn update_process_size(
        &self,
        sandbox_id: impl Into<String>,
        process_id: impl Into<String>,
        cols: i64,
        rows: i64,
    ) -> crate::error::Result<crate::models::SandboxProcess> {
        let mut params = HashMap::new();
        params.insert("cols".to_string(), json!(cols));
        params.insert("rows".to_string(), json!(rows));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let process_id = process_id.into();
        if process_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"processId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/processes/{processId}/size"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id))
            .replace("{processId}", &Client::encode_path(&process_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }

    /// Stop or start a sandbox. Stopping saves every file in the sandbox,
    /// including packages installed anywhere in it, then frees its compute. A stop
    /// answers at once with the sandbox `stopping`, and it becomes `stopped` when
    /// its files are saved; it cannot be started again until then. If the save
    /// fails, the sandbox keeps running and returns to `ready`. A stopped sandbox
    /// does not count toward your plan's running sandboxes. Starting brings it
    /// back with its files, variables and preview URLs, at a new sandbox URL.
    /// Running processes do not survive a stop. A stopped sandbox also starts by
    /// itself on the next call that runs a command, starts a process or works on
    /// its files. Calls on an existing process, and listing processes or ports,
    /// never start it: a stopped sandbox has no processes and no listening ports.
    pub async fn update_status(
        &self,
        sandbox_id: impl Into<String>,
        status: impl Into<String>,
    ) -> crate::error::Result<crate::models::Sandbox> {
        let mut params = HashMap::new();
        params.insert("status".to_string(), json!(status.into()));
        let mut api_headers = HashMap::new();
        api_headers.insert("content-type".to_string(), "application/json".to_string());
        api_headers.insert("accept".to_string(), "application/json".to_string());

        let sandbox_id = sandbox_id.into();
        if sandbox_id.is_empty() {
            return Err(crate::error::AppwriteError::new(
                0,
                "Missing required parameter: \"sandboxId\"",
                None,
                String::new(),
            ));
        }

        let path = "/sandboxes/{sandboxId}/status"
            .to_string()
            .replace("{sandboxId}", &Client::encode_path(&sandbox_id));

        self.client
            .call(Method::PATCH, &path, Some(api_headers), Some(params))
            .await
    }
}

impl crate::services::Service for Sandboxes {
    fn client(&self) -> &Client {
        &self.client
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandboxes_creation() {
        let client = Client::new();
        let service = Sandboxes::new(&client);
        assert!(service.client().endpoint().contains("cloud.appwrite.io/v1"));
    }
}
