use std::path::PathBuf;

use super::super::options::Scope;
use super::*;

fn parse_words(words: &[&str]) -> Option<Invocation> {
    parse(words.iter().map(OsString::from))
}

fn request(words: &[&str]) -> Request {
    match parse_words(words) {
        Some(Invocation::Setup(request)) => request,
        other => panic!("expected a setup request, got {other:?}"),
    }
}

#[test]
fn a_normal_launch_is_not_setup() {
    assert_eq!(parse_words(&[]), None);
    assert_eq!(parse_words(&["--minimized"]), None);
    assert_eq!(parse_words(&["--minimized", "--setup"]), None);
}

#[test]
fn accepts_the_switches_of_released_updaters() {
    let passive = request(&["--setup", "/P", "/R"]);
    assert_eq!(passive.mode, Mode::Install);
    assert!(passive.passive && passive.relaunch && !passive.silent);

    let silent = request(&["--setup", "/s", "/r"]);
    assert!(silent.silent && silent.relaunch && !silent.passive);
}

#[test]
fn everything_after_args_belongs_to_the_app() {
    let request = request(&[
        "--setup",
        "/P",
        "/R",
        "/UPDATE",
        "/ARGS",
        "--minimized",
        "/S",
    ]);
    assert_eq!(request.relaunch_args, ["--minimized", "/S"]);
    assert!(!request.silent);
}

#[test]
fn uninstall_remembers_where_it_came_from() {
    let request = request(&["--uninstall", "/S", "--installed-at", r"C:\Apps\Step Away"]);
    assert_eq!(request.mode, Mode::Uninstall);
    assert!(request.silent);
    assert_eq!(
        request.installed_at,
        Some(PathBuf::from(r"C:\Apps\Step Away"))
    );
}

#[test]
fn worker_tasks_survive_the_command_line() {
    let location = PathBuf::from(r"C:\Program Files\Step Away");
    for task in [
        Task::Install {
            scope: Scope::AllUsers,
            location: location.clone(),
            desktop_shortcut: true,
        },
        Task::Uninstall {
            scope: Scope::CurrentUser,
            location,
        },
    ] {
        let mut args = vec![OsString::from(WORKER_FLAG), "pipe".into()];
        args.extend(task.to_args().map(OsString::from));
        assert_eq!(
            parse(args),
            Some(Invocation::Worker {
                pipe: "pipe".into(),
                task
            })
        );
    }
}

#[test]
fn an_incomplete_worker_task_is_refused() {
    assert_eq!(parse_words(&[WORKER_FLAG, "pipe", "install"]), None);
    assert_eq!(
        parse_words(&[WORKER_FLAG, "pipe", "format", "all-users", r"C:\"]),
        None
    );
}
