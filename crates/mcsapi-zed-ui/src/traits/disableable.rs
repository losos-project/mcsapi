/// A trait for elements that can be disabled. Generally used to implement disabling an element's interactivity and changing its appearance to reflect that it is disabled.
pub trait Disableable {
    /// Sets whether the element is disabled.
    #[must_use]
    fn disabled(self, disabled: bool) -> Self;
}
