//! Native Linux & Proton/SLR game launcher and process tracker.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("game {0} is already running")]
    AlreadyRunning(u32),
    #[error("game {0} is not running")]
    NotRunning(u32),
    #[error("failed to spawn game process: {0}")]
    Spawn(#[from] std::io::Error),
}

/// Runtime mode for launching a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LaunchRuntime {
    Native,
    Proton {
        proton_bin: PathBuf,
        compat_data_path: PathBuf,
        client_install_path: PathBuf,
    },
}

/// Complete specification needed to spawn a game process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub app_id: u32,
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub cwd: PathBuf,
    pub runtime: LaunchRuntime,
}

/// Builds a `LaunchSpec` for a native Linux or Proton game, applying `%command%` launch options.
pub fn build_launch_spec(
    app_id: u32,
    executable: PathBuf,
    cwd: PathBuf,
    runtime: LaunchRuntime,
    custom_launch_options: Option<&str>,
) -> LaunchSpec {
    let mut env = HashMap::new();
    env.insert("SteamAppId".to_string(), app_id.to_string());
    env.insert("SteamGameId".to_string(), app_id.to_string());

    let (base_program, base_args) = match &runtime {
        LaunchRuntime::Native => (executable, Vec::new()),
        LaunchRuntime::Proton {
            proton_bin,
            compat_data_path,
            client_install_path,
        } => {
            env.insert(
                "STEAM_COMPAT_DATA_PATH".to_string(),
                compat_data_path.to_string_lossy().to_string(),
            );
            env.insert(
                "STEAM_COMPAT_CLIENT_INSTALL_PATH".to_string(),
                client_install_path.to_string_lossy().to_string(),
            );
            (
                proton_bin.clone(),
                vec!["run".to_string(), executable.to_string_lossy().to_string()],
            )
        }
    };

    let (program, args) = apply_launch_options(base_program, base_args, custom_launch_options);

    LaunchSpec {
        app_id,
        program,
        args,
        env,
        cwd,
        runtime,
    }
}

fn apply_launch_options(
    base_program: PathBuf,
    base_args: Vec<String>,
    custom_launch_options: Option<&str>,
) -> (PathBuf, Vec<String>) {
    let Some(opts) = custom_launch_options
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return (base_program, base_args);
    };

    let tokens: Vec<String> = opts.split_whitespace().map(str::to_string).collect();
    if let Some(pos) = tokens.iter().position(|t| t == "%command%") {
        let prefix = &tokens[..pos];
        let suffix = &tokens[pos + 1..];
        if let Some((wrapper, wrapper_args)) = prefix.split_first() {
            let mut full_args = wrapper_args.to_vec();
            full_args.push(base_program.to_string_lossy().to_string());
            full_args.extend(base_args);
            full_args.extend_from_slice(suffix);
            (PathBuf::from(wrapper), full_args)
        } else {
            let mut full_args = base_args;
            full_args.extend_from_slice(suffix);
            (base_program, full_args)
        }
    } else {
        let mut full_args = base_args;
        full_args.extend(tokens);
        (base_program, full_args)
    }
}

struct RunningGame {
    child: Child,
    started_at: Instant,
}

/// Tracks active game processes and elapsed session playtime.
#[derive(Default)]
pub struct GameProcessManager {
    running: HashMap<u32, RunningGame>,
}

impl GameProcessManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn launch(&mut self, spec: &LaunchSpec) -> Result<(), LaunchError> {
        self.poll_exited();
        if self.running.contains_key(&spec.app_id) {
            return Err(LaunchError::AlreadyRunning(spec.app_id));
        }

        let mut cmd = Command::new(&spec.program);
        cmd.args(&spec.args)
            .envs(&spec.env)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if spec.cwd.is_dir() {
            cmd.current_dir(&spec.cwd);
        }

        let child = cmd.spawn()?;
        self.running.insert(
            spec.app_id,
            RunningGame {
                child,
                started_at: Instant::now(),
            },
        );
        Ok(())
    }

    pub fn stop(&mut self, app_id: u32) -> Result<Duration, LaunchError> {
        let mut entry = self
            .running
            .remove(&app_id)
            .ok_or(LaunchError::NotRunning(app_id))?;
        let _ = entry.child.kill();
        let _ = entry.child.wait();
        Ok(entry.started_at.elapsed())
    }

    pub fn is_running(&mut self, app_id: u32) -> bool {
        self.poll_exited();
        self.running.contains_key(&app_id)
    }

    /// Reaps any exited games and returns `(app_id, elapsed_duration)` for each.
    pub fn poll_exited(&mut self) -> Vec<(u32, Duration)> {
        let mut finished = Vec::new();
        let ids: Vec<u32> = self.running.keys().copied().collect();
        for id in ids {
            if let Some(entry) = self.running.get_mut(&id) {
                if let Ok(Some(_)) = entry.child.try_wait() {
                    if let Some(done) = self.running.remove(&id) {
                        finished.push((id, done.started_at.elapsed()));
                    }
                }
            }
        }
        finished
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_launch_spec_with_command_wrapper() {
        let spec = build_launch_spec(
            400,
            PathBuf::from("/games/portal/hl2.sh"),
            PathBuf::from("/games/portal"),
            LaunchRuntime::Native,
            Some("gamemoderun %command% -novid -console"),
        );

        assert_eq!(spec.program, PathBuf::from("gamemoderun"));
        assert_eq!(
            spec.args,
            vec!["/games/portal/hl2.sh", "-novid", "-console"]
        );
        assert_eq!(spec.env.get("SteamAppId").map(String::as_str), Some("400"));
        assert!(!spec.env.contains_key("STEAM_COMPAT_DATA_PATH"));
    }

    #[test]
    fn proton_launch_spec_sets_compat_env() {
        let spec = build_launch_spec(
            108710,
            PathBuf::from("/games/AlanWake/AlanWake.exe"),
            PathBuf::from("/games/AlanWake"),
            LaunchRuntime::Proton {
                proton_bin: PathBuf::from("/steam/Proton 9.0/proton"),
                compat_data_path: PathBuf::from("/steam/steamapps/compatdata/108710"),
                client_install_path: PathBuf::from("/steam"),
            },
            Some("-skipintro"),
        );

        assert_eq!(spec.program, PathBuf::from("/steam/Proton 9.0/proton"));
        assert_eq!(
            spec.args,
            vec!["run", "/games/AlanWake/AlanWake.exe", "-skipintro"]
        );
        assert_eq!(
            spec.env.get("STEAM_COMPAT_DATA_PATH").map(String::as_str),
            Some("/steam/steamapps/compatdata/108710")
        );
        assert_eq!(
            spec.env
                .get("STEAM_COMPAT_CLIENT_INSTALL_PATH")
                .map(String::as_str),
            Some("/steam")
        );
    }
}
