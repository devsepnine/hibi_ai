use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

const ROOT: &str = "HIBI_TEST_PUBLICATION_ROOT";
const ROLE: &str = "HIBI_TEST_PUBLICATION_ROLE";
const POINT: &str = "HIBI_TEST_PUBLICATION_POINT";

pub(crate) fn fixture() -> Option<(PathBuf, String)> {
    Some((std::env::var_os(ROOT)?.into(), std::env::var(ROLE).ok()?))
}

pub(crate) fn pause(point: &str) -> Result<()> {
    if std::env::var(POINT).ok().as_deref() != Some(point) {
        return Ok(());
    }
    let (root, _) = fixture().context("Missing publication fixture")?;
    std::fs::write(root.join("entered"), point)?;
    let deadline = Instant::now() + Duration::from_secs(15);
    while !root.join("release").exists() {
        anyhow::ensure!(Instant::now() < deadline, "Publication barrier timed out");
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

fn command(test: &str, root: &Path, role: &str) -> Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command
        .args(["--exact", test, "--nocapture"])
        .env(ROOT, root)
        .env(ROLE, role)
        .env("HOME", root)
        .env("USERPROFILE", root)
        .env("XDG_CONFIG_HOME", root.join(".config"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", root.join("global-config"))
        .env_remove(POINT)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(command)
}

pub(crate) fn run(test: &str, root: &Path, role: &str) -> Result<()> {
    let result = super::run_with_timeout(&mut command(test, root, role)?, 10, |_, e| e.into())?
        .context("Publication recovery subprocess timed out")?;
    anyhow::ensure!(
        result.status.success(),
        "Publication subprocess failed: {} {}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(())
}

pub(crate) struct PausedPublication(Child);

impl PausedPublication {
    pub(crate) fn start(test: &str, root: &Path, point: &str) -> Result<Self> {
        let mut child = Self(command(test, root, "write")?.env(POINT, point).spawn()?);
        let deadline = Instant::now() + Duration::from_secs(5);
        while !root.join("entered").exists() {
            anyhow::ensure!(
                child.0.try_wait()?.is_none(),
                "Publication writer exited before the barrier"
            );
            anyhow::ensure!(
                Instant::now() < deadline,
                "Publication writer did not pause"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        Ok(child)
    }

    pub(crate) fn interrupt(&mut self) -> Result<()> {
        self.0.kill()?;
        anyhow::ensure!(!self.0.wait()?.success(), "Writer was not interrupted");
        Ok(())
    }
}

impl Drop for PausedPublication {
    fn drop(&mut self) {
        if self.0.try_wait().is_ok_and(|status| status.is_none()) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
