//! What a display says of itself in its EDID (VESA E-EDID 1.3 and 1.4).

use mcsapi_shell::DisplayIdentity;

/// The parts of a base block read here.
enum Field {
    Magic = 0,
    Maker = 8,
    Serial = 12,
    Descriptors = 54,
}

/// A base block's length, and a descriptor's.
enum Length {
    Block = 128,
    Descriptor = 18,
}

/// Which text a descriptor holds.
enum Text {
    Serial = 0xff,
    Name = 0xfc,
}

/// A display's EDID.
pub(super) struct Edid<'a>(&'a [u8]);

impl<'a> Edid<'a> {
    /// The EDID in `bytes`, if they start with a base block.
    pub(super) fn new(bytes: &'a [u8]) -> Option<Self> {
        let block = bytes.get(..Length::Block as usize)?;
        block[Field::Magic as usize..]
            .starts_with(&[0, 255, 255, 255, 255, 255, 255, 0])
            .then_some(Self(block))
    }

    /// Which display it is. One without a serial number in words says the
    /// number in the block, unless that is 0.
    pub(super) fn identity(&self) -> DisplayIdentity {
        let serial = self.text(&Text::Serial).or_else(|| self.number());
        DisplayIdentity::new(
            self.make(),
            self.text(&Text::Name).unwrap_or_default(),
            serial.unwrap_or_default(),
        )
    }

    /// Three letters of five bits each, `A` being 1.
    fn make(&self) -> String {
        let at = Field::Maker as usize;
        let packed = u16::from_be_bytes([self.0[at], self.0[at + 1]]);
        [10, 5, 0]
            .into_iter()
            .filter_map(|shift| u8::try_from(packed >> shift & 0x1f).ok())
            .filter(|letter| (1..=26).contains(letter))
            .map(|letter| char::from(b'A' + letter - 1))
            .collect()
    }

    fn number(&self) -> Option<String> {
        let bytes = self.0[Field::Serial as usize..].first_chunk()?;
        let number = u32::from_le_bytes(*bytes);
        (number != 0).then(|| number.to_string())
    }

    /// The text of the descriptor of this kind, which a line break ends.
    fn text(&self, kind: &Text) -> Option<String> {
        let tag = match kind {
            Text::Serial => Text::Serial as u8,
            Text::Name => Text::Name as u8,
        };
        self.0[Field::Descriptors as usize..]
            .as_chunks::<{ Length::Descriptor as usize }>()
            .0
            .iter()
            .take(4)
            .find(|d| d.starts_with(&[0, 0, 0, tag]))
            .map(|d| {
                d[5..]
                    .iter()
                    .take_while(|&&byte| byte != b'\n')
                    .filter(|byte| (b' '..=b'~').contains(byte))
                    .map(|&byte| char::from(byte))
                    .collect::<String>()
                    .trim()
                    .to_owned()
            })
            .filter(|text| !text.is_empty())
    }
}

#[cfg(test)]
mod tests;
