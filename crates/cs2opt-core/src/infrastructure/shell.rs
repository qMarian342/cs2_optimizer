//! PowerShell / CLI runner. Never opens a console window.

use crate::domain::{CommandOutput, CommandRunner, OptError, OptResult};
use std::process::Command;

pub struct SystemCommandRunner;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

impl CommandRunner for SystemCommandRunner {
    fn run(&self, program: &str, args: &[&str]) -> OptResult<CommandOutput> {
        let mut cmd = Command::new(program);
        cmd.args(args);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let out = cmd
            .output()
            .map_err(|e| OptError::command(format!("{program} {}", args.join(" ")), e))?;
        let result = CommandOutput {
            code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        };
        log::debug!("{program} {:?} -> {}", args, result.code);
        Ok(result)
    }

    fn powershell(&self, script: &str) -> OptResult<CommandOutput> {
        let full = format!(
            "$ErrorActionPreference='Continue'; $ProgressPreference='SilentlyContinue'; \
             [Console]::OutputEncoding=[System.Text.Encoding]::UTF8; {script}"
        );
        // -EncodedCommand (Base64 UTF-16LE) sidesteps every command-line quoting pitfall.
        let encoded = base64_utf16le(&full);
        self.run(
            "powershell.exe",
            &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-EncodedCommand", &encoded],
        )
    }
}

fn base64_utf16le(s: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = s.encode_utf16().flat_map(|w| w.to_le_bytes()).collect();
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Run a command and turn a non-zero exit code into an error.
pub fn run_ok(runner: &dyn CommandRunner, program: &str, args: &[&str]) -> OptResult<CommandOutput> {
    let out = runner.run(program, args)?;
    if !out.success() {
        let msg = if out.stderr.trim().is_empty() { out.stdout.trim() } else { out.stderr.trim() };
        return Err(OptError::command(format!("{program} {}", args.join(" ")), format!("exit {}: {msg}", out.code)));
    }
    Ok(out)
}

pub fn ps_ok(runner: &dyn CommandRunner, script: &str) -> OptResult<CommandOutput> {
    let out = runner.powershell(script)?;
    if !out.success() {
        return Err(OptError::command("powershell", format!("exit {}: {}", out.code, out.stderr.trim())));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn b64() {
        // "ab" UTF-16LE = 61 00 62 00 -> "YQBiAA=="
        assert_eq!(super::base64_utf16le("ab"), "YQBiAA==");
        assert_eq!(super::base64_utf16le("a"), "YQA=");
    }
}
