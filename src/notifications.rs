use gpui::{App, SharedString, SystemNotification};

pub fn welcome_back(minutes_away: u64, cx: &App) {
    let unit = if minutes_away == 1 {
        "minute"
    } else {
        "minutes"
    };
    show(
        "welcome-back",
        "Welcome back!",
        format!("You were away for {minutes_away} {unit}."),
        cx,
    );
}

/// Reports something the user asked for that did not happen.
pub fn failure(title: &'static str, cx: &App) {
    show(
        "failure",
        title,
        "Step Away wrote the details to its log file.",
        cx,
    );
}

/// A notification replaces the last one shown with the same tag.
fn show(tag: &'static str, title: &'static str, body: impl Into<SharedString>, cx: &App) {
    cx.show_system_notification(SystemNotification {
        tag: tag.into(),
        title: title.into(),
        body: body.into(),
        actions: Vec::new(),
    });
}
