use super::*;
use std::{cell::RefCell, rc::Rc, sync::atomic::AtomicBool, time::Instant};

#[test]
#[ignore = "owned child fixture; invoked only by the runner tests"]
fn child_fixture() {
    let Ok(mode) = std::env::var("RJT_CHILD_FIXTURE") else {
        return;
    };
    match mode.as_str() {
        "success" => {
            println!("fixture stdout");
            eprintln!("fixture stderr");
        }
        "failure" => std::process::exit(9),
        "overflow" => {
            for _ in 0..200 {
                println!("{}", "x".repeat(100));
            }
        }
        "stderr-overflow" => {
            for _ in 0..200 {
                eprintln!("{}", "x".repeat(100));
            }
        }
        "sleep" => std::thread::sleep(Duration::from_secs(60)),
        _ => panic!("unknown fixture mode"),
    }
}
fn fixture(mode: &str) -> CommandSpec {
    CommandSpec {
        program: std::env::current_exe().unwrap().into(),
        args: vec![
            "--exact".into(),
            "release::publisher::child::tests::child_fixture".into(),
            "--ignored".into(),
            "--nocapture".into(),
        ],
        env: vec![("RJT_CHILD_FIXTURE".into(), mode.into())],
    }
}
fn gate<'a>(now: &'a mut dyn FnMut() -> u64, flag: &'a AtomicBool) -> Gate<'a> {
    Gate {
        published: 1000,
        expires: 2000,
        deadline: Instant::now() + Duration::from_secs(5),
        now,
        cancelled: flag,
    }
}

#[test]
fn real_children_are_bounded_reaped_and_unwind_safe() {
    let flag = AtomicBool::new(false);
    for (mode, expected) in [
        ("success", None),
        ("failure", Some(PublisherError::Untrusted)),
        ("overflow", Some(PublisherError::Output)),
        ("stderr-overflow", Some(PublisherError::Output)),
        ("sleep", Some(PublisherError::Timeout)),
    ] {
        let mut clock = || 1500;
        let mut budget = gate(&mut clock, &flag);
        if mode == "sleep" {
            budget.deadline = Instant::now() + Duration::from_millis(100);
        }
        let process = RefCell::new(None);
        let started = Instant::now();
        let result = run_with(&fixture(mode), &mut budget, &mut |spec| {
            let child = spawn(spec)?;
            *process.borrow_mut() = Some(child.guard.0.processes[0].clone());
            Ok(Box::new(child))
        });
        if let Some(error) = expected {
            assert_eq!(result, Err(error));
        } else {
            assert!(
                String::from_utf8(result.unwrap())
                    .unwrap()
                    .contains("fixture stdout")
            );
        }
        assert!(process.borrow().as_ref().unwrap().exit_status().is_some());
        assert!(started.elapsed() < Duration::from_secs(10));
    }
    for panic in [false, true] {
        let process = RefCell::new(None);
        // Use a shared cell so the clock can observe admission without borrowing conflicts.
        let admitted = Rc::new(std::cell::Cell::new(false));
        let watched = admitted.clone();
        let mut clock = || {
            if watched.get() {
                if panic {
                    panic!("private backend marker");
                } else {
                    flag.store(true, std::sync::atomic::Ordering::Release);
                }
            }
            1500
        };
        let mut budget = gate(&mut clock, &flag);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_with(&fixture("sleep"), &mut budget, &mut |spec| {
                let child = spawn(spec)?;
                *process.borrow_mut() = Some(child.guard.0.processes[0].clone());
                admitted.set(true);
                Ok(Box::new(child))
            })
        }));
        if panic {
            assert!(result.is_err());
        } else {
            assert_eq!(result.unwrap(), Err(PublisherError::Cancelled));
        }
        assert!(process.borrow().as_ref().unwrap().exit_status().is_some());
        flag.store(false, std::sync::atomic::Ordering::Release);
    }
}

#[test]
fn deterministic_operation_failures_and_late_checks_never_approve() {
    struct Fake {
        read_error: Option<io::ErrorKind>,
        status_error: bool,
        status: Option<bool>,
        dropped: Rc<std::cell::Cell<bool>>,
    }
    impl Running for Fake {
        fn read(&mut self, _: &mut dyn Write, _: &mut dyn Write) -> io::Result<()> {
            match self.read_error {
                Some(kind) => Err(kind.into()),
                None => Ok(()),
            }
        }
        fn status(&self) -> io::Result<Option<bool>> {
            if self.status_error {
                Err(io::Error::other("private backend marker"))
            } else {
                Ok(self.status)
            }
        }
    }
    impl Drop for Fake {
        fn drop(&mut self) {
            self.dropped.set(true);
        }
    }
    let flag = AtomicBool::new(false);
    for (read_error, status_error, status, error) in [
        (Some(io::ErrorKind::Other), false, None, PublisherError::Io),
        (None, true, None, PublisherError::Io),
        (
            Some(io::ErrorKind::TimedOut),
            false,
            Some(false),
            PublisherError::Untrusted,
        ),
    ] {
        let mut clock = || 1500;
        let mut budget = gate(&mut clock, &flag);
        let dropped = Rc::new(std::cell::Cell::new(false));
        assert_eq!(
            run_with(&fixture("unused"), &mut budget, &mut |_| Ok(Box::new(
                Fake {
                    read_error,
                    status_error,
                    status,
                    dropped: dropped.clone()
                }
            ))),
            Err(error)
        );
        assert!(dropped.get());
    }
    let mut clock = || 1500;
    let mut budget = gate(&mut clock, &flag);
    assert!(
        String::from_utf8(run_command(&fixture("success"), &mut budget).unwrap())
            .unwrap()
            .contains("fixture stdout")
    );
    assert_eq!(
        run_with(&fixture("unused"), &mut budget, &mut |_| Err(
            PublisherError::Unavailable
        )),
        Err(PublisherError::Unavailable)
    );
    let missing = CommandSpec {
        program: std::env::temp_dir().join("missing-publisher-tool").into(),
        args: vec![],
        env: vec![],
    };
    assert_eq!(
        run_command(&missing, &mut budget),
        Err(PublisherError::Unavailable)
    );
    let mut capture = Capture::default();
    capture.write_all(&vec![0; MAX_OUTPUT]).unwrap();
    capture.flush().unwrap();
    assert!(capture.write_all(&[1]).is_err());
    assert_eq!(capture.bytes.len(), MAX_OUTPUT);
    assert!(capture.overflow);
}

#[test]
fn communication_setup_failure_reaps_the_already_started_child() {
    let command = fixture("sleep");
    let job = Exec::cmd(command.program)
        .args(command.args)
        .env_extend(command.env)
        .stdin(Redirection::Null)
        .stdout(Redirection::Pipe)
        .stderr(Redirection::Pipe)
        .start()
        .unwrap();
    let process = job.processes[0].clone();
    assert_eq!(
        attach(job, &mut |_| Err(io::Error::other(
            "private backend marker"
        )))
        .err()
        .unwrap(),
        PublisherError::Io
    );
    assert!(process.exit_status().is_some());
}

#[test]
fn preadmission_late_expiry_and_eof_before_exit_are_checked() {
    use std::cell::Cell;
    struct Empty {
        polls: Cell<usize>,
        time: Rc<Cell<u64>>,
        expire: bool,
    }
    impl Running for Empty {
        fn read(&mut self, _: &mut dyn Write, _: &mut dyn Write) -> io::Result<()> {
            Ok(())
        }
        fn status(&self) -> io::Result<Option<bool>> {
            self.polls.set(self.polls.get() + 1);
            if self.polls.get() == 1 && !self.expire {
                return Ok(None);
            }
            if self.expire {
                self.time.set(2000);
            }
            Ok(Some(true))
        }
    }
    for expire in [false, true] {
        let flag = AtomicBool::new(false);
        let time = Rc::new(Cell::new(1500));
        let mut clock = || time.get();
        let mut budget = gate(&mut clock, &flag);
        assert_eq!(
            run_with(&fixture("unused"), &mut budget, &mut |_| Ok(Box::new(
                Empty {
                    polls: Cell::new(0),
                    time: time.clone(),
                    expire
                }
            ))),
            if expire {
                Err(PublisherError::Freshness)
            } else {
                Ok(vec![])
            }
        );
    }
    let flag = AtomicBool::new(true);
    let mut clock = || 1500;
    assert_eq!(
        run_with(
            &fixture("unused"),
            &mut gate(&mut clock, &flag),
            &mut |_| panic!("cancelled work must not start")
        ),
        Err(PublisherError::Cancelled)
    );
}
