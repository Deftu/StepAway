use gpui::{Context, Div, ParentElement, PathPromptOptions, Styled, div, px};
use std::path::{Component, Path, PathBuf};

use super::SetupWindow;
use crate::sys::platform::setup::window::segmented::Segmented;
use crate::sys::platform::setup::{Options, Scope};
use crate::ui::components::{Button, ButtonKind, Row, Switch, card};
use crate::ui::shell;
use crate::ui::theme::{TextStyles, Theme};

const SCOPES: [Scope; 2] = [Scope::CurrentUser, Scope::AllUsers];

impl SetupWindow {
    pub(super) fn render_choices(&self, theme: &Theme, cx: &mut Context<Self>) -> Div {
        let options = &self.choices.options;
        let change = self.change();

        let scope = Segmented::new(
            "Install for",
            &["Just me", "Everyone"],
            SCOPES
                .iter()
                .position(|scope| *scope == options.scope)
                .unwrap_or_default(),
            84.,
            cx.listener(|this, &index: &usize, _, cx| {
                this.choices.set_scope(SCOPES[index]);
                cx.notify();
            }),
        );
        let folder = Button::new(
            "folder",
            "Change",
            ButtonKind::Quiet,
            cx.listener(|this, _, _, cx| this.pick_folder(cx)),
        );

        let rows = vec![
            Row::new("Install for", self.scope_description(), scope),
            Row::new("Folder", shortened(&options.location), folder),
            Row::new(
                "Start with your computer",
                "Opens in the tray when you sign in.",
                self.option_switch(
                    "Start with your computer",
                    options.launch_on_boot,
                    |options, on| options.launch_on_boot = on,
                    cx,
                ),
            ),
            Row::new(
                "Desktop shortcut",
                "It's in the Start menu either way.",
                self.option_switch(
                    "Desktop shortcut",
                    options.desktop_shortcut,
                    |options, on| options.desktop_shortcut = on,
                    cx,
                ),
            ),
        ];

        let note = match &self.choices.problem {
            Some(problem) => div().text_color(theme.error_text).child(problem.clone()),
            None => div()
                .text_color(theme.text_muted)
                .children(self.replacement_note()),
        };
        let start = Button::new(
            "start",
            change.button(),
            ButtonKind::Lit(theme.accent),
            cx.listener(|this, _, window, cx| this.start(window, cx)),
        )
        .enabled(self.choices.problem.is_none());

        shell::page(change.title(), theme)
            .child(card(rows, theme))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(note.flex_1().min_w_0().body_sm())
                    .child(start),
            )
    }

    fn scope_description(&self) -> &'static str {
        match (self.choices.asks_permission, self.choices.options.scope) {
            (true, _) => "Windows will ask for permission.",
            (false, Scope::CurrentUser) => "No administrator needed.",
            (false, Scope::AllUsers) => "Every account on this computer gets it.",
        }
    }

    fn replacement_note(&self) -> Option<String> {
        let version = self.existing.as_ref()?.version.as_ref()?;
        Some(format!(
            "Replaces version {version} and keeps your settings."
        ))
    }

    fn option_switch(
        &self,
        label: &'static str,
        on: bool,
        set: impl Fn(&mut Options, bool) + 'static,
        cx: &mut Context<Self>,
    ) -> Switch {
        let this = cx.entity();
        Switch::new(label, on, move |on, _, cx| {
            this.update(cx, |this, cx| {
                set(&mut this.choices.options, on);
                cx.notify();
            });
        })
    }

    fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose".into()),
        });
        self.task = Some(cx.spawn(async move |this, cx| {
            let folder = match picked.await {
                Ok(Ok(folders)) => folders.and_then(|folders| folders.into_iter().next()),
                Ok(Err(err)) => {
                    log::error!("The folder picker failed: {err:#}");
                    None
                }
                Err(_) => None,
            };
            if let Some(folder) = folder {
                let _ = this.update(cx, |this, cx| {
                    this.choices.set_folder(folder);
                    cx.notify();
                });
            }
        }));
    }
}

/// Leaves out folders in the middle of a long path, since the ends tell the most.
fn shortened(path: &Path) -> String {
    const MAX_LENGTH: usize = 52;

    let mut label = path.display().to_string();
    let mut folders: Vec<Component> = path.components().skip(2).collect();
    let Some(Component::Prefix(drive)) = path.components().next() else {
        return label;
    };
    while label.chars().count() > MAX_LENGTH && folders.len() > 1 {
        folders.remove(0);
        let rest: PathBuf = folders.iter().collect();
        label = format!(
            "{}\\…\\{}",
            drive.as_os_str().to_string_lossy(),
            rest.display()
        );
    }
    label
}
