#[cfg(not(feature = "i32"))]
/// The integer type used for currencies.
pub type Currency = i64;

#[cfg(feature = "i32")]
/// The integer type used for currencies.
pub type Currency = i32;
