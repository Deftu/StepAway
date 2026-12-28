mod client;
mod status;

use anyhow::Result;
use cargo_packager_updater::Update;
use futures::StreamExt;
use futures::channel::mpsc;
use gpui::{AppContext, AsyncApp, Context, Entity, Task, WeakEntity};

use crate::state::AppState;
use crate::sys;
use crate::tray::Tray;

pub use status::Status;

pub struct Updater {
    state: Entity<AppState>,
    status: Status,
    task: Option<Task<()>>,
}

impl Updater {
    /// Starts with a check, so an update is on offer by the time the window opens.
    pub fn new(state: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            state,
            status: Status::UpToDate,
            task: None,
        };
        this.check(cx);
        this
    }

    pub fn status(&self) -> &Status {
        &self.status
    }

    /// Checks for an update, or installs the one already found.
    pub fn advance(&mut self, cx: &mut Context<Self>) {
        match &self.status {
            Status::UpToDate | Status::CheckFailed => self.check(cx),
            Status::Available(update) | Status::InstallFailed(update) => {
                self.install(update.clone(), cx);
            }
            Status::Managed | Status::Checking | Status::Downloading(_) => {}
        }
    }

    fn check(&mut self, cx: &mut Context<Self>) {
        let Some(target) = sys::update_target() else {
            self.set_status(Status::Managed, cx);
            return;
        };

        self.set_status(Status::Checking, cx);
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move { client::find_update(target) })
                .await;
            let status = match result {
                Ok(Some(update)) => Status::Available(Box::new(update)),
                Ok(None) => Status::UpToDate,
                Err(err) => {
                    log::error!("Update check failed: {err:#}");
                    Status::CheckFailed
                }
            };
            let _ = this.update(cx, |this, cx| this.set_status(status, cx));
        }));
    }

    fn install(&mut self, update: Box<Update>, cx: &mut Context<Self>) {
        self.set_status(Status::Downloading(Some(0)), cx);
        let state = self.state.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = match download(&this, update.clone(), cx).await {
                Ok(package) => install_package(state, update.clone(), package, cx).await,
                Err(err) => Err(err),
            };

            cx.update(|cx| match result {
                Ok(()) => {
                    sys::prepare_restart(cx);
                    cx.restart();
                }
                Err(err) => {
                    log::error!("Update failed: {err:#}");
                    let _ = this.update(cx, |this, cx| {
                        this.set_status(Status::InstallFailed(update), cx);
                    });
                }
            });
        }));
    }

    fn set_status(&mut self, status: Status, cx: &mut Context<Self>) {
        self.status = status;
        cx.notify();
    }
}

/// Downloads the package while passing its progress on to the status.
async fn download(
    updater: &WeakEntity<Updater>,
    update: Box<Update>,
    cx: &mut AsyncApp,
) -> Result<Vec<u8>> {
    let (sender, mut progress) = mpsc::unbounded();
    let package = cx.background_spawn(async move {
        client::download(&update, |percent| {
            let _ = sender.unbounded_send(percent);
        })
    });

    while let Some(percent) = progress.next().await {
        let _ = updater.update(cx, |this, cx| {
            this.set_status(Status::Downloading(percent), cx);
        });
    }
    package.await
}

/// On Windows this only returns if it fails: the installer replaces the process without going
/// through a normal quit, so everything a quit does has to happen first.
async fn install_package(
    state: Entity<AppState>,
    update: Box<Update>,
    package: Vec<u8>,
    cx: &mut AsyncApp,
) -> Result<()> {
    cx.update(|cx| {
        state.update(cx, |state, _| state.flush());
        Tray::set_visible(false, cx);
    });

    let result = cx
        .background_spawn(async move { update.install(package) })
        .await;
    if result.is_err() {
        cx.update(|cx| Tray::set_visible(true, cx));
    }
    Ok(result?)
}
