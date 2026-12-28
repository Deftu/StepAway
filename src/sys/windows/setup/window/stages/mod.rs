//! What the sheet shows, from the first question to the result.

mod choose;
mod confirm;
mod message;
mod working;

use anyhow::Error;
use futures::StreamExt;
use gpui::{
    Animation, AnimationExt, AnyElement, Context, IntoElement, SharedString, Styled, Window,
};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::SetupWindow;
use super::choices::Change;
use super::job::Job;
use crate::sys::platform::setup::{
    EXIT_DECLINED, EXIT_FAILED, EXIT_SUCCESS, Mode, PermissionDeclined, Progress, launch_installed,
};
use crate::ui::theme::{BASE, Theme, ease};

/// Setup can be done within a blink, which would look like nothing happened.
const SHORTEST_WORK: Duration = Duration::from_millis(900);

pub enum Stage {
    Choose,
    ConfirmRemoval,
    /// Empty until the first report comes in.
    Working(Option<Progress>),
    Installed {
        location: PathBuf,
    },
    Removed,
    Failed {
        title: SharedString,
        message: SharedString,
        can_retry: bool,
    },
}

impl Stage {
    pub fn first(mode: Mode) -> Self {
        match mode {
            Mode::Install => Self::Choose,
            Mode::Uninstall => Self::ConfirmRemoval,
        }
    }

    pub fn nothing_to_remove() -> Self {
        Self::Failed {
            title: "Nothing to remove".into(),
            message: "Step Away isn't installed on this computer.".into(),
            can_retry: false,
        }
    }

    fn failed(err: &Error) -> Self {
        let title = if err.is::<PermissionDeclined>() {
            "Windows needs your permission"
        } else {
            "That didn't work"
        };
        Self::Failed {
            title: title.into(),
            message: err.to_string().into(),
            can_retry: true,
        }
    }

    pub fn is_working(&self) -> bool {
        matches!(self, Self::Working(_))
    }

    pub fn is_asking(&self) -> bool {
        matches!(self, Self::Choose | Self::ConfirmRemoval)
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Choose => "choose",
            Self::ConfirmRemoval => "confirm-removal",
            Self::Working(_) => "working",
            Self::Installed { .. } => "installed",
            Self::Removed => "removed",
            Self::Failed { .. } => "failed",
        }
    }
}

impl SetupWindow {
    pub(super) fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let job = match (self.request.mode, &self.existing) {
            (Mode::Install, _) => Job::Install(self.choices.options.clone()),
            (Mode::Uninstall, Some(existing)) => Job::Uninstall {
                existing: existing.clone(),
                remove_settings: !self.keeps_settings,
            },
            (Mode::Uninstall, None) => return,
        };

        self.stage = Stage::Working(None);
        cx.notify();
        self.task = Some(cx.spawn_in(window, async move |this, cx| {
            let shortest_work = cx.background_executor().timer(SHORTEST_WORK);
            let mut job = job.start();
            while let Some(progress) = job.progress.next().await {
                let _ = this.update(cx, |this, cx| {
                    this.stage = Stage::Working(Some(progress));
                    cx.notify();
                });
            }
            let result = job.finish().await;
            shortest_work.await;

            let _ = this.update_in(cx, |this, window, cx| {
                match result {
                    Ok(location) => this.on_done(location, window),
                    Err(err) => this.on_failed(&err),
                }
                cx.notify();
            });
        }));
    }

    fn on_done(&mut self, location: PathBuf, window: &mut Window) {
        self.exit_code.set(EXIT_SUCCESS);
        if self.request.passive {
            self.relaunch(&location);
            window.remove_window();
        }
        self.stage = match self.request.mode {
            Mode::Install => Stage::Installed { location },
            Mode::Uninstall => Stage::Removed,
        };
    }

    fn on_failed(&mut self, err: &Error) {
        log::error!("Setup did not finish: {err:#}");
        self.exit_code.set(if err.is::<PermissionDeclined>() {
            EXIT_DECLINED
        } else {
            EXIT_FAILED
        });
        self.stage = Stage::failed(err);

        // An updater has already closed the app, so a failed update has to bring the old one back.
        if self.request.passive
            && let Some(existing) = &self.existing
        {
            self.relaunch(&existing.location);
        }
        // Trying again starts from whatever is left. A copy that was only partly removed stays selected.
        if self.request.mode == Mode::Install {
            self.existing = self.request.find_existing();
        }
    }

    fn relaunch(&self, location: &Path) {
        if self.request.relaunch
            && let Err(err) = launch_installed(location, &self.request.relaunch_args)
        {
            log::error!("{err:#}");
        }
    }

    fn change(&self) -> Change {
        Change::from(self.existing.as_ref())
    }

    pub(super) fn render_stage(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let page = match &self.stage {
            Stage::Choose => self.render_choices(theme, cx),
            Stage::ConfirmRemoval => self.render_confirmation(theme, cx),
            Stage::Working(progress) => self.render_progress(*progress, theme),
            Stage::Installed { location } => self.render_installed(location, theme, cx),
            Stage::Removed => self.render_removed(theme),
            Stage::Failed {
                title,
                message,
                can_retry,
            } => self.render_failure(title.clone(), message.clone(), *can_retry, theme, cx),
        };

        page.with_animation(
            self.stage.name(),
            Animation::new(BASE).with_easing(ease),
            |page, progress| page.opacity(progress),
        )
        .into_any_element()
    }
}
