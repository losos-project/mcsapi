use super::*;

/// A machine that takes this long for what is always its own, and this long
/// for the pixels of a layer.
struct Machine {
    processor: Duration,
    card: Duration,
    /// Nanoseconds for a thousand pixels, on each.
    layer: [u64; 2],
}

impl Machine {
    /// The processor's part after many frames of `layers`.
    fn settles(&self, layers: &[u64]) -> f64 {
        let mut shares = Shares::default();
        let (mut processor, mut card) = (Duration::ZERO, Duration::ZERO);
        for frame in 0..1000 {
            let taken = shares.for_processor(layers, Duration::from_millis(8));
            let taken: u64 = taken.iter().sum();
            let took = |pixels: u64, rate: u64| Duration::from_nanos(pixels * rate / 1000);
            let drawn = took(taken, self.layer[0]);
            shares.layers_took(taken, drawn);
            let frame_took = [
                self.processor + drawn,
                self.card + took(layers.iter().sum::<u64>() - taken, self.layer[1]),
            ];
            shares.drew(frame_took[0], frame_took[1]);
            if frame >= 500 {
                processor += frame_took[0];
                card += frame_took[1];
            }
        }
        processor.as_secs_f64() / (processor + card).as_secs_f64()
    }
}

#[test]
fn both_come_to_take_the_same_time() {
    let busy_card = Machine {
        processor: Duration::from_micros(800),
        card: Duration::from_micros(3000),
        layer: [2500, 200],
    };
    let part = busy_card.settles(&[2_000_000, 40_000, 300_000]);
    assert!((0.49..0.51).contains(&part), "{part}");
}

#[test]
fn a_busy_processor_is_given_nothing_more() {
    let busy_processor = Machine {
        processor: Duration::from_micros(3000),
        card: Duration::from_micros(500),
        layer: [2500, 200],
    };
    let part = busy_processor.settles(&[2_000_000, 40_000]);
    let least = 3000.0 / (3000.0 + 500.0 + 2040.0 * 0.2);
    assert!((part - least).abs() < 0.01, "{part}");
}

#[test]
fn a_frame_is_not_made_late_for_an_even_split() {
    let mut shares = Shares::default();
    shares.drew(Duration::ZERO, Duration::from_secs(1));
    // Four nanoseconds for each pixel.
    let taken = |spare| shares.for_processor(&[8_000_000, 1000], spare);
    assert_eq!(taken(Duration::from_millis(8)), [1_999_000, 1000]);
    assert_eq!(taken(Duration::from_secs(2)), [8_000_000, 1000]);
    assert_eq!(taken(Duration::ZERO), [0, 0]);
}

#[test]
fn before_the_first_frame_the_card_draws() {
    let shares = Shares::default();
    assert_eq!(shares.for_processor(&[100], Duration::from_millis(8)), [0]);
    assert_eq!(shares.processor(), None);
}
