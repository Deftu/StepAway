//! The window of the installer and uninstaller.

mod choices;
mod job;
mod segmented;
mod side;
mod stages;

use gpui::{
    AppContext, Context, FocusHandle, IntoElement, ParentElement, QuitMode, Render, Subscription,
    Task, Window,
};
use std::cell::Cell;
use std::rc::Rc;

use super::{EXIT_DECLINED, Existing, Mode, Request};
use crate::ui::theme::Theme;
use crate::ui::{self, shell};
use choices::Choices;
use stages::Stage;

/// Runs until the window closes and returns the exit code of the process.
pub fn show(request: &Request) -> u8 {
    // Closing the window before anything happened counts as declining.
    let exit_code = Rc::new(Cell::new(EXIT_DECLINED));

    let request = request.clone();
    let shared_exit_code = exit_code.clone();
    let application = gpui_platform::application().with_quit_mode(QuitMode::LastWindowClosed);
    application.run(move |cx| {
        ui::init(cx);
        let options = shell::window_options("Step Away setup", cx);
        let window = cx.open_window(options, |window, cx| {
            cx.new(|cx| SetupWindow::new(request, shared_exit_code, window, cx))
        });

        cx.spawn(async move |cx| {
            let opened = window.await;
            cx.update(|cx| match opened {
                Ok(_) => cx.activate(true),
                Err(err) => {
                    log::error!("Failed to open the setup window: {err:#}");
                    cx.quit();
                }
            });
        })
        .detach();
    });

    exit_code.get()
}

struct SetupWindow {
    request: Request,
    /// The copy to update or remove.
    existing: Option<Existing>,
    /// What the user picked, kept for trying again.
    choices: Choices,
    keeps_settings: bool,
    stage: Stage,
    exit_code: Rc<Cell<u8>>,
    task: Option<Task<()>>,
    focus: FocusHandle,
    _subscription: Subscription,
}

impl SetupWindow {
    fn new(
        request: Request,
        exit_code: Rc<Cell<u8>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);

        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            this.read_with(cx, |this, _| !this.stage.is_working())
                .unwrap_or(true)
        });

        let existing = request.find_existing();
        let mut this = Self {
            choices: Choices::suggested(existing.as_ref()),
            keeps_settings: true,
            stage: if request.mode == Mode::Uninstall && existing.is_none() {
                Stage::nothing_to_remove()
            } else {
                Stage::first(request.mode)
            },
            existing,
            request,
            exit_code,
            task: None,
            focus,
            _subscription: cx.observe_window_appearance(window, |_, window, _| window.refresh()),
        };
        if this.request.passive && this.stage.is_asking() {
            this.start(window, cx);
        }
        this
    }
}

impl Render for SetupWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window);
        let page = self.render_stage(&theme, cx);

        shell::frame(&self.focus, &theme)
            .child(shell::title_bar(None, !self.stage.is_working(), &theme))
            .child(shell::body(
                side::render(&theme),
                shell::sheet(&theme).child(page),
            ))
    }
}
