use crate::core::cancellation::CancellationToken;
use std::{
    ffi::OsString,
    io::{self, Read},
    path::PathBuf,
    process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, ExitStatus, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(crate) struct ProcessSpec {
    program: OsString,
    args: Vec<OsString>,
    working_directory: Option<PathBuf>,
    environment: Vec<(OsString, OsString)>,
    clear_environment: bool,
    windows_creation_flags: Option<u32>,
}

impl ProcessSpec {
    pub(crate) fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            working_directory: None,
            environment: Vec::new(),
            clear_environment: false,
            windows_creation_flags: None,
        }
    }

    pub(crate) fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    #[allow(dead_code)]
    pub(crate) fn current_dir(mut self, path: PathBuf) -> Self {
        self.working_directory = Some(path);
        self
    }

    #[allow(dead_code)]
    pub(crate) fn env(mut self, key: impl Into<OsString>, value: impl Into<OsString>) -> Self {
        self.environment.push((key.into(), value.into()));
        self
    }

    #[allow(dead_code)]
    pub(crate) fn clear_env(mut self) -> Self {
        self.clear_environment = true;
        self
    }

    pub(crate) fn windows_creation_flags(mut self, flags: u32) -> Self {
        self.windows_creation_flags = Some(flags);
        self
    }

    fn command(self) -> io::Result<Command> {
        if self.program.is_empty() || has_nul(&self.program) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Process executable is empty or contains a NUL byte",
            ));
        }
        if self.args.iter().any(has_nul) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Process argument contains a NUL byte",
            ));
        }
        if self
            .environment
            .iter()
            .any(|(key, value)| has_nul(key) || has_nul(value))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Process environment contains a NUL byte",
            ));
        }
        if self
            .working_directory
            .as_ref()
            .is_some_and(|path| has_nul(&path.as_os_str().to_owned()))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Process working directory contains a NUL byte",
            ));
        }

        let mut command = Command::new(self.program);
        command.args(self.args);
        if let Some(working_directory) = self.working_directory {
            command.current_dir(working_directory);
        }
        if self.clear_environment {
            command.env_clear();
        }
        command.envs(self.environment);
        #[cfg(windows)]
        if let Some(flags) = self.windows_creation_flags {
            use std::os::windows::process::CommandExt;
            command.creation_flags(flags);
        }
        Ok(command)
    }
}

fn has_nul(value: &OsString) -> bool {
    value.to_string_lossy().contains('\0')
}

pub(crate) struct ManagedProcess(Child);

impl ManagedProcess {
    pub(crate) fn take_stdin(&mut self) -> Option<ChildStdin> {
        self.0.stdin.take()
    }

    pub(crate) fn take_stdout(&mut self) -> Option<ChildStdout> {
        self.0.stdout.take()
    }

    pub(crate) fn take_stderr(&mut self) -> Option<ChildStderr> {
        self.0.stderr.take()
    }

    pub(crate) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.0.try_wait()
    }

    pub(crate) fn wait(&mut self) -> io::Result<ExitStatus> {
        self.0.wait()
    }

    pub(crate) fn terminate(&mut self) -> io::Result<()> {
        self.0.kill()
    }
}

pub(crate) fn spawn(
    spec: ProcessSpec,
    stdin: Stdio,
    stdout: Stdio,
    stderr: Stdio,
) -> io::Result<ManagedProcess> {
    let mut command = spec.command()?;
    command.stdin(stdin).stdout(stdout).stderr(stderr);
    command.spawn().map(ManagedProcess)
}

pub(crate) fn run_output_with_timeout(
    spec: ProcessSpec,
    timeout: Duration,
    cancellation: &CancellationToken,
) -> io::Result<Output> {
    let mut child = spawn(spec, Stdio::piped(), Stdio::piped(), Stdio::piped())?;
    let stdout = child
        .take_stdout()
        .ok_or_else(|| io::Error::other("Process stdout was not captured"))?;
    let stderr = child
        .take_stderr()
        .ok_or_else(|| io::Error::other("Process stderr was not captured"))?;
    let stdout_reader = thread::spawn(move || read_all(stdout));
    let stderr_reader = thread::spawn(move || read_all(stderr));
    let deadline = Instant::now() + timeout;

    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(error) => {
                let _ = child.terminate();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(error);
            }
        }
        if cancellation.is_cancelled() {
            let _ = child.terminate();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Process was cancelled",
            ));
        }
        if Instant::now() >= deadline {
            let _ = child.terminate();
            let _ = child.wait();
            let _ = stdout_reader.join();
            let _ = stderr_reader.join();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Process exceeded its time limit",
            ));
        }
        thread::sleep(Duration::from_millis(25));
    };

    let stdout = stdout_reader
        .join()
        .map_err(|_| io::Error::other("Process stdout reader stopped unexpectedly"))??;
    let stderr = stderr_reader
        .join()
        .map_err(|_| io::Error::other("Process stderr reader stopped unexpectedly"))??;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}

fn read_all(mut reader: impl Read) -> io::Result<Vec<u8>> {
    let mut output = Vec::new();
    reader.read_to_end(&mut output)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::{run_output_with_timeout, ProcessSpec};
    use crate::core::cancellation::CancellationToken;
    use std::time::Duration;

    #[cfg(windows)]
    #[test]
    fn process_output_is_captured() {
        let spec = ProcessSpec::new("cmd.exe").args(["/C", "echo architecture-check"]);
        let output =
            run_output_with_timeout(spec, Duration::from_secs(5), &CancellationToken::default())
                .unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("architecture-check"));
    }

    #[cfg(unix)]
    #[test]
    fn process_output_is_captured() {
        let spec = ProcessSpec::new("sh").args(["-c", "printf architecture-check"]);
        let output =
            run_output_with_timeout(spec, Duration::from_secs(5), &CancellationToken::default())
                .unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("architecture-check"));
    }

    #[test]
    fn executable_is_required() {
        let result = ProcessSpec::new("").command();
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn null_bytes_are_rejected_in_arguments() {
        let result = ProcessSpec::new("cmd.exe")
            .args(["bad\0argument"])
            .command();
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidInput);
    }

    #[test]
    fn cancelled_process_returns_interrupted() {
        let token = CancellationToken::default();
        token.cancel();
        #[cfg(windows)]
        let spec = ProcessSpec::new("cmd.exe").args(["/C", "ping -n 10 127.0.0.1"]);
        #[cfg(unix)]
        let spec = ProcessSpec::new("sh").args(["-c", "sleep 10"]);
        let result = run_output_with_timeout(spec, Duration::from_secs(20), &token);
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Interrupted);
    }
}
