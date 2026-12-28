use anyhow::{Context, Result};
use futures::channel::mpsc::UnboundedSender;
use gpui::{App, Global};
use std::sync::Arc;
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

use crate::app::AppEvent;
use crate::identity::APP_NAME;

pub struct Tray(TrayIcon);

impl Global for Tray {}

impl Tray {
    pub fn install(events: UnboundedSender<AppEvent>, cx: &mut App) {
        match build(events) {
            Ok(icon) => cx.set_global(Self(icon)),
            Err(err) => log::error!("Failed to create the tray icon: {err:#}"),
        }
    }

    /// The icon disappears once the returned value is dropped.
    pub fn take(cx: &mut App) -> Option<Self> {
        cx.has_global::<Self>().then(|| cx.remove_global::<Self>())
    }

    pub fn set_visible(visible: bool, cx: &mut App) {
        if let Some(Self(icon)) = cx.try_global::<Self>()
            && let Err(err) = icon.set_visible(visible)
        {
            log::warn!("Failed to change the tray icon visibility: {err}");
        }
    }
}

fn build(events: UnboundedSender<AppEvent>) -> Result<TrayIcon> {
    let show_item = MenuItem::with_id("show", "Settings", true, None);
    let quit_item = MenuItem::with_id("quit", "Quit", true, None);
    let menu = Menu::with_items(&[&show_item, &quit_item])?;

    let menu_events = events.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let event = match event.id.as_ref() {
            "show" => AppEvent::ShowSettings,
            "quit" => AppEvent::Quit,
            _ => return,
        };
        let _ = menu_events.unbounded_send(event);
    })));

    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = events.unbounded_send(AppEvent::ShowSettings);
        }
    }));

    TrayIconBuilder::new()
        .with_tooltip(APP_NAME)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(load_icon()?)
        .build()
        .context("failed to add the icon to the tray")
}

fn load_icon() -> Result<Icon> {
    let image =
        image::load_from_memory(include_bytes!("../assets/app-icon/32x32.png"))?.into_rgba8();
    let (width, height) = image.dimensions();
    Ok(Icon::from_rgba(image.into_raw(), width, height)?)
}
