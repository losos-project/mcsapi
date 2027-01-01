//! What a job from another thread has drawn.

use super::*;

#[test]
fn a_job_that_only_looks_has_nothing_drawn() {
    let (sender, jobs) = channel::channel();
    let remote = Remote(sender);
    let mut shell = 0;
    assert!(remote.run(|shell| *shell += 1));
    assert!(remote.look(|shell| *shell += 1));
    assert!(jobs.recv().unwrap().run(&mut shell));
    assert!(!jobs.recv().unwrap().run(&mut shell));
    assert_eq!(shell, 2);
    drop(jobs);
    assert!(!remote.look(|_| {}));
}
