use super::*;

#[test]
fn waiting_is_no_work() {
    let clock = Clock::start();
    std::thread::sleep(Duration::from_millis(50));
    assert!(clock.passed() >= Duration::from_millis(50));
    assert!(clock.worked() < Duration::from_millis(25));
}
