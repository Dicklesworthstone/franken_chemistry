//! A worker may point Git at an exported candidate. Tests that create their
//! own repositories also call library code that spawns Git. Isolate the
//! whole test without changing another thread's process environment.

/// Return true only after this exact test passed in an independent process.
pub fn ran_in_child() -> bool {
    let redirects = [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_COMMON_DIR",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    ];
    if redirects.iter().all(|k| std::env::var_os(k).is_none()) {
        return false;
    }
    rerun(|cmd| {
        for key in redirects {
            cmd.env_remove(key);
        }
    });
    true
}

/// Run the calling test again in a process of its own, with the environment `change` gives it. Panics unless it passed.
pub fn rerun(change: impl FnOnce(&mut std::process::Command)) {
    let thread = std::thread::current();
    let test = thread.name().expect("libtest thread name");
    let mut cmd = std::process::Command::new(std::env::current_exe().expect("test binary"));
    change(&mut cmd);
    let out = cmd
        .args(["--exact", test, "--show-output", "--format", "pretty"])
        .output()
        .expect("run isolated Git test");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let pass = format!("test {test} ... ok");
    assert!(
        out.status.success() && stdout.lines().any(|line| line == pass),
        "{test} did not pass in isolation\n{stdout}\n{stderr}"
    );
    // Forward the captured evidence, without duplicating libtest result lines.
    if let Some((_, captured)) = stdout.split_once(&format!("---- {test} stdout ----\n")) {
        print!(
            "{}",
            captured.split("\nsuccesses:\n").next().unwrap_or_default()
        );
    }
    eprint!("{stderr}");
}
