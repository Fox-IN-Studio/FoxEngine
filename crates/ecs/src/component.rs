/// Component trait marker
pub trait Component: Send + Sync + 'static {}

// Blanket implementation for all types that meet the requirements
impl<T: Send + Sync + 'static> Component for T {}
