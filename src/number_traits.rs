use std::ops::{Add, Sub};

macro_rules! checked_impl {
    ($trait_name:ident, $method:ident, $t:ty) => {
        impl $trait_name for $t {
            #[inline]
            fn $method(&self, v: &$t) -> Option<$t> {
                <$t>::$method(*self, *v)
            }
        }
    };
}

pub trait CheckedAdd: Sized + Add<Self, Output = Self> {
    /// Adds two numbers, checking for overflow. If overflow happens, `None` is
    /// returned.
    fn checked_add(&self, v: &Self) -> Option<Self>;
}

checked_impl!(CheckedAdd, checked_add, u8);
checked_impl!(CheckedAdd, checked_add, u16);
checked_impl!(CheckedAdd, checked_add, u32);
checked_impl!(CheckedAdd, checked_add, u64);
checked_impl!(CheckedAdd, checked_add, usize);
checked_impl!(CheckedAdd, checked_add, u128);

checked_impl!(CheckedAdd, checked_add, i8);
checked_impl!(CheckedAdd, checked_add, i16);
checked_impl!(CheckedAdd, checked_add, i32);
checked_impl!(CheckedAdd, checked_add, i64);
checked_impl!(CheckedAdd, checked_add, isize);
checked_impl!(CheckedAdd, checked_add, i128);

/// Performs subtraction that returns `None` instead of wrapping around on underflow.
pub trait CheckedSub: Sized + Sub<Self, Output = Self> {
    /// Subtracts two numbers, checking for underflow. If underflow happens,
    /// `None` is returned.
    fn checked_sub(&self, v: &Self) -> Option<Self>;
}

checked_impl!(CheckedSub, checked_sub, u8);
checked_impl!(CheckedSub, checked_sub, u16);
checked_impl!(CheckedSub, checked_sub, u32);
checked_impl!(CheckedSub, checked_sub, u64);
checked_impl!(CheckedSub, checked_sub, usize);
checked_impl!(CheckedSub, checked_sub, u128);

checked_impl!(CheckedSub, checked_sub, i8);
checked_impl!(CheckedSub, checked_sub, i16);
checked_impl!(CheckedSub, checked_sub, i32);
checked_impl!(CheckedSub, checked_sub, i64);
checked_impl!(CheckedSub, checked_sub, isize);
checked_impl!(CheckedSub, checked_sub, i128);

/// Convert a number from one base representation to another
/// # Panics
/// If either base is outside the range of 2..10 inclusive
pub trait ConvertBase: Sized {
    /// Convert a number from a representation in base A to that in base B
    fn convert_base(self, from_base: Self, to_base: Self) -> Result<Self, BaseError>;
}

/// Errors for base conversion
#[derive(Debug, Eq, PartialEq)]
pub enum BaseError {
    InvalidValue,
    Overflow,
}

macro_rules! convert {
    ($t:ty) => {
        impl ConvertBase for $t {
            fn convert_base(mut self, from_base: Self, to_base: Self) -> Result<Self, BaseError> {
                assert!((2..=10).contains(&from_base));
                assert!((2..=10).contains(&to_base));
                let mut value = 0;
                let mut place = 1;
                while self != 0 {
                    let dig = self % 10;
                    // To handle negative values, check that the digit has
                    // a smaller magnitude than the base. Can't use abs here
                    // because unsigned don't have it.
                    if dig / from_base != 0 {
                        return Err(BaseError::InvalidValue);
                    }
                    value += dig * place;
                    self /= 10;
                    if self != 0 {
                        place *= from_base;
                    }
                }
                let mut result: Self = 0;
                place = 1;
                while value != 0 {
                    result = result
                        .checked_add(
                            (value % to_base)
                                .checked_mul(place)
                                .ok_or(BaseError::Overflow)?,
                        )
                        .ok_or(BaseError::Overflow)?;
                    value /= to_base;
                    if value != 0 {
                        place = place.checked_mul(10).ok_or(BaseError::Overflow)?;
                    }
                }
                Ok(result)
            }
        }
    };
}

convert!(u8);
convert!(u16);
convert!(u32);
convert!(u64);
convert!(usize);
convert!(u128);

convert!(i8);
convert!(i16);
convert!(i32);
convert!(i64);
convert!(isize);
convert!(i128);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_convert_3_to_2() {
        let expected = Ok(101);
        let actual = 12_isize.convert_base(3, 2);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_2_to_3() {
        let expected = Ok(12);
        let actual = 101_u16.convert_base(2, 3);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_oct_to_dec() {
        let expected = Ok(123);
        let actual = 173_u32.convert_base(8, 10);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_dec_to_oct() {
        let expected = Ok(173);
        let actual = 123_i128.convert_base(10, 8);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_bad_value_for_base_convert() {
        let expected = Err(BaseError::InvalidValue);
        let actual = 19_i32.convert_base(8, 10);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_overflow_on_encode_mul() {
        let expected = Err(BaseError::Overflow);
        let actual = 147_u8.convert_base(10, 7);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_overflow_on_encode_add() {
        let expected = Err(BaseError::Overflow);
        let actual = 140_u8.convert_base(10, 7);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_overflow_on_encode_place() {
        let expected = Err(BaseError::Overflow);
        let actual = 255_u8.convert_base(10, 2);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_negative() {
        let expected = Ok(-101);
        let actual = (-12_i64).convert_base(3, 2);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_base_convert_place_doesnt_explode() {
        let expected = Ok(200);
        let actual = 200_u8.convert_base(10, 10);
        assert_eq!(expected, actual);
    }
}
