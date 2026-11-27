//! CS2 engine configuration modules (files under the Steam/CS2 install).

pub mod autoexec;
pub mod launch_options;
pub mod video;

use crate::domain::{Cs2Install, ModuleContext, OptError, OptResult};

pub fn require_install(ctx: &ModuleContext) -> OptResult<&Cs2Install> {
    ctx.hardware
        .cs2
        .as_ref()
        .ok_or_else(|| OptError::NotApplicable("CS2 installation not found".into()))
}

/// CS2 rewrites its config files on exit, so editing them while it runs is pointless.
pub fn require_cs2_closed(ctx: &ModuleContext) -> OptResult<()> {
    if (ctx.is_process_running)("cs2.exe") {
        return Err(OptError::Precondition("Close CS2 first (it overwrites its config on exit)".into()));
    }
    Ok(())
}
