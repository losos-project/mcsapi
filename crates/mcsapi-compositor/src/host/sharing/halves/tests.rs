use super::*;

#[test]
fn the_log_says_the_part_of_each() {
    let mut sum = Sum::default();
    let (processor, card) = (Duration::from_millis(1), Duration::from_millis(3));
    assert_eq!(sum.add(processor, card, WINDOW), None);
    let said = sum.add(processor, card, Duration::ZERO).unwrap();
    let begins = "who drew: processor 25 %, card 75 %; 1.00 ms and 3.00 ms a frame, 2 frames";
    assert!(said.starts_with(begins), "{said}");
    assert_eq!(sum.frames, 0);
}
