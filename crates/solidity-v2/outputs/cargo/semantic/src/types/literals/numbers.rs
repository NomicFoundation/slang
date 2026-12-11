use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use num_bigint::BigInt;
use num_integer::Integer as _;
use num_rational::BigRational;
use num_traits::cast::ToPrimitive;
use num_traits::{Num, One, Signed, Zero};
use slang_solidity_v2_ir::ir;

use crate::types::{FixedPointNumberType, IntegerType, LiteralKind, Type};

#[derive(Clone, Debug, PartialEq)]
pub enum Number {
    Integer(BigInt),
    Rational(BigRational),
}

/// The integer a hex number literal spells, whatever its type (a 40-digit one is an `address`).
pub fn value_of_hex_number_expression(
    hex_number_expression: &ir::HexNumberExpression,
) -> Option<BigInt> {
    let hex = hex_number_expression.literal.unparse();
    // Skip `0x` prefix and parse the hexadecimal number.
    // `BigInt::from_str_radix` can handle `_` separators.
    BigInt::from_str_radix(&hex[2..], 16).ok()
}

impl Number {
    pub(crate) fn from_hex_number_expression(
        hex_number_expression: &ir::HexNumberExpression,
    ) -> Option<Self> {
        value_of_hex_number_expression(hex_number_expression).map(Self::Integer)
    }

    pub(crate) fn from_decimal_number_expression(
        decimal_number_expression: &ir::DecimalNumberExpression,
    ) -> Option<Self> {
        let number = Self::from_decimal_literal(decimal_number_expression.literal.unparse())?;

        // The unit applies after the literal's limits are checked.
        Some(match &decimal_number_expression.unit {
            Some(unit) => number.with_unit(&number_unit_multiplier(unit)),
            None => number,
        })
    }

    /// The value of a decimal literal like `1_000`, `1.5e3` or `2E-4`, or
    /// `None` if it isn't valid.
    ///
    /// A value that takes more than 4096 bits is invalid, and so is an exponent
    /// outside `i32`.
    ///
    /// Note: This function follows `solc` checks to avoid divergent behaviour.
    fn from_decimal_literal(literal: &str) -> Option<Self> {
        let mut literal = literal.to_owned();
        literal.retain(|c| c != '_');
        let (mantissa, exponent) = match literal.split_once(['e', 'E']) {
            Some((mantissa, exponent)) => (mantissa, Some(exponent)),
            None => (literal.as_str(), None),
        };
        // The mantissa's digits, read as an integer, and how many of them
        // follow the `.`.
        let (numerator, fraction_len) = match mantissa.split_once('.') {
            Some((integer, fraction)) => (
                BigInt::from_str(&format!("{integer}{fraction}")).ok()?,
                fraction.len(),
            ),
            None => (BigInt::from_str(mantissa).ok()?, 0),
        };

        // `0E...` is zero, whatever the exponent.
        if numerator.is_zero() {
            return Some(Self::Integer(BigInt::zero()));
        }

        let exponent = match exponent {
            Some(exponent) => exponent.parse::<i32>().ok()?,
            None => 0,
        };
        let fraction_len = u32::try_from(fraction_len).ok()?;

        // The limit holds the mantissa in its reduced form: its numerator
        // against a positive exponent, its denominator against a negative one.
        if exponent != 0 {
            let (reduced_numerator, reduced_denominator) = if fraction_len == 0 {
                (numerator.clone(), BigInt::one())
            } else {
                BigRational::new(numerator.clone(), pow10(fraction_len)).into_raw()
            };
            let bounded = if exponent > 0 {
                reduced_numerator
            } else {
                reduced_denominator
            };
            if !fits_precision_base10(&bounded, exponent.unsigned_abs()) {
                return None;
            }
        }

        // The value is `numerator * 10^shift`, an integer unless `shift` is
        // negative.
        let shift = i64::from(exponent) - i64::from(fraction_len);
        let shift_abs = u32::try_from(shift.unsigned_abs()).ok()?;
        Some(match shift.cmp(&0) {
            Ordering::Equal => Self::Integer(numerator),
            Ordering::Greater => Self::Integer(numerator * pow10(shift_abs)),
            Ordering::Less => Self::from_rational(BigRational::new(numerator, pow10(shift_abs))),
        })
    }

    /// This number scaled by a unit's multiplier, like `ether`'s `10^18`.
    fn with_unit(self, multiplier: &BigInt) -> Self {
        match self {
            Self::Integer(value) => Self::Integer(value * multiplier),
            Self::Rational(value) => {
                Self::from_rational(value * BigRational::from(multiplier.clone()))
            }
        }
    }

    pub fn from_literal_kind(kind: &LiteralKind) -> Option<Self> {
        match kind {
            LiteralKind::Integer { value } => Some(Self::Integer(value.clone())),
            LiteralKind::HexInteger { value, .. } => Some(Self::Integer(value.clone().into())),
            LiteralKind::Rational { value } => Some(Self::Rational(value.clone())),
            LiteralKind::HexString { .. } | LiteralKind::String { .. } => None,
        }
    }

    pub(crate) fn into_integer(self) -> Option<BigInt> {
        match self {
            Self::Integer(value) => Some(value),
            Self::Rational(_) => None,
        }
    }

    pub(crate) fn as_integer(&self) -> Option<&BigInt> {
        match self {
            Self::Integer(value) => Some(value),
            Self::Rational(_) => None,
        }
    }

    pub(crate) fn to_literal_kind(&self) -> LiteralKind {
        match self {
            Self::Integer(value) => LiteralKind::Integer {
                value: value.clone(),
            },
            Self::Rational(value) => LiteralKind::Rational {
                value: value.clone(),
            },
        }
    }

    pub fn is_zero(&self) -> bool {
        match self {
            Self::Integer(value) => value.is_zero(),
            Self::Rational(value) => value.is_zero(),
        }
    }

    pub fn is_negative(&self) -> bool {
        match self {
            Self::Integer(value) => value.is_negative(),
            Self::Rational(value) => value.is_negative(),
        }
    }

    fn to_rational(&self) -> BigRational {
        match self {
            Self::Integer(value) => BigRational::from(value.clone()),
            Self::Rational(value) => value.clone(),
        }
    }

    /// Constructs from a `BigRational`, normalising to `Integer` when the
    /// denominator reduces to one.
    fn from_rational(value: BigRational) -> Self {
        if value.is_integer() {
            Self::Integer(value.to_integer())
        } else {
            Self::Rational(value)
        }
    }

    pub(crate) fn negate(&self) -> Self {
        match self {
            Self::Integer(value) => Self::Integer(-value),
            Self::Rational(value) => Self::Rational(-value.clone()),
        }
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Self::Integer(lhs + rhs),
            _ => Self::from_rational(self.to_rational() + other.to_rational()),
        }
    }

    pub(crate) fn sub(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Self::Integer(lhs - rhs),
            _ => Self::from_rational(self.to_rational() - other.to_rational()),
        }
    }

    pub(crate) fn mul(&self, other: &Self) -> Self {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Self::Integer(lhs * rhs),
            _ => Self::from_rational(self.to_rational() * other.to_rational()),
        }
    }

    /// Solidity literal arithmetic uses rational division even between two
    /// integer literals — `5 / 2` yields the rational `5/2`, not the integer
    /// `2`. Only division by zero returns `None`.
    pub(crate) fn div(&self, other: &Self) -> Option<Self> {
        if other.is_zero() {
            // TODO(validation) SDR[1737]: division by zero
            return None;
        }
        Some(Self::from_rational(
            self.to_rational() / other.to_rational(),
        ))
    }

    pub(crate) fn rem(&self, other: &Self) -> Option<Self> {
        if other.is_zero() {
            // TODO(validation) SDR[1737]: division by zero
            return None;
        }
        Some(Self::from_rational(
            self.to_rational() % other.to_rational(),
        ))
    }

    /// Raises to a whole exponent. An exponent of zero gives one, and a base
    /// of zero, one or minus one gives zero, one, or plus or minus one,
    /// whatever the exponent. Any other base takes an
    /// exponent whose magnitude fits in 32 bits, and a negative exponent
    /// inverts the result.
    pub(crate) fn pow(&self, exponent: &Self) -> Option<Self> {
        let exponent = exponent.as_integer()?;
        if exponent.is_zero() {
            return Some(Self::Integer(BigInt::one()));
        }
        if let Self::Integer(base) = self {
            if base.is_zero() || base.is_one() {
                return Some(self.clone());
            }
            if *base == -BigInt::one() {
                let sign = if exponent.is_odd() { -1 } else { 1 };
                return Some(Self::Integer(BigInt::from(sign)));
            }
        }

        // TODO(validation) SDR[1738]: validate range of exponent
        let exp_abs = exponent.magnitude().to_u32()?;
        let raised = match self {
            Self::Integer(base) => Self::Integer(base.pow(exp_abs)),
            Self::Rational(base) => {
                let exp_i32 = i32::try_from(exp_abs).ok()?;
                Self::from_rational(base.pow(exp_i32))
            }
        };
        if exponent.is_negative() {
            // The base isn't zero, so neither is `raised`, and `recip` can't
            // divide by zero.
            Some(Self::from_rational(raised.to_rational().recip()))
        } else {
            Some(raised)
        }
    }

    pub(crate) fn bit_or(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Some(Self::Integer(lhs | rhs)),
            _ => None,
        }
    }

    pub(crate) fn bit_xor(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Some(Self::Integer(lhs ^ rhs)),
            _ => None,
        }
    }

    pub(crate) fn bit_not(&self) -> Option<Self> {
        match self {
            Self::Integer(value) => Some(Self::Integer(!value)),
            Self::Rational(_) => None,
        }
    }

    pub(crate) fn bit_and(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Some(Self::Integer(lhs & rhs)),
            _ => None,
        }
    }

    pub(crate) fn shl(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Some(Self::Integer(lhs << rhs.to_u32()?)),
            _ => None,
        }
    }

    pub(crate) fn shr(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Integer(lhs), Self::Integer(rhs)) => Some(Self::Integer(lhs >> rhs.to_u32()?)),
            _ => None,
        }
    }
}

/// Human-readable form used in diagnostics: `int_const N` for an integer and
/// `rational_const N / D` for a rational. A value whose decimal form exceeds
/// 32 digits is abbreviated to its first and last four digits.
impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn readable_digits(value: &BigInt) -> String {
            let digits = value.to_string();
            if digits.len() > 32 {
                let omitted = digits.len() - 8;
                format!(
                    "{}...({omitted} digits omitted)...{}",
                    &digits[..4],
                    &digits[digits.len() - 4..],
                )
            } else {
                digits
            }
        }

        match self {
            Self::Integer(value) => write!(f, "int_const {}", readable_digits(value)),
            Self::Rational(value) => write!(
                f,
                "rational_const {} / {}",
                readable_digits(value.numer()),
                readable_digits(value.denom()),
            ),
        }
    }
}

fn pow10(exponent: u32) -> BigInt {
    BigInt::from(10u32).pow(exponent)
}

/// Whether `mantissa * 10^exponent` fits in the 4096 bits of a rational
/// constant, estimated without building the value.
///
/// The estimate adds the mantissa's bits to `exponent * log2(10)`, rounded
/// through an `f64`, rather than measuring the value itself, because `solc`
/// does (`fitsPrecisionBaseX`): an exact measure would accept or reject
/// different literals.
fn fits_precision_base10(mantissa: &BigInt, exponent: u32) -> bool {
    const BITS_MAX: u64 = 4096;

    if mantissa.is_zero() {
        return true;
    }

    let most_significant_bit = mantissa.bits() - 1;
    if most_significant_bit > BITS_MAX {
        return false;
    }

    // `exponent` is at most `i32::MAX` in magnitude, so this is exact enough.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let exponent_bits = (f64::from(exponent) * std::f64::consts::LOG2_10).floor() as u64;

    most_significant_bit + exponent_bits < BITS_MAX
}

fn number_unit_multiplier(unit: &ir::NumberUnit) -> BigInt {
    match unit {
        ir::NumberUnit::WeiKeyword(_) | ir::NumberUnit::SecondsKeyword(_) => BigInt::from(1u32),
        ir::NumberUnit::GweiKeyword(_) => BigInt::from(10u64.pow(9)),
        ir::NumberUnit::EtherKeyword(_) => BigInt::from(10u64.pow(18)),
        ir::NumberUnit::MinutesKeyword(_) => BigInt::from(60u32),
        ir::NumberUnit::HoursKeyword(_) => BigInt::from(60u32 * 60),
        ir::NumberUnit::DaysKeyword(_) => BigInt::from(60u32 * 60 * 24),
        ir::NumberUnit::WeeksKeyword(_) => BigInt::from(60u32 * 60 * 24 * 7),
    }
}

/// Number of bits required to hold `value` as a Solidity integer of the given
/// signedness:
/// - unsigned: exactly `value.bits()` (with at least 1, so zero still has a
///   positive width).
/// - signed positive: `value.bits() + 1` (one extra bit for the sign).
/// - signed negative: `(-value - 1).bits() + 1` (two's-complement width).
fn integer_bits_required(value: &BigInt, signed: bool) -> u32 {
    if !signed {
        debug_assert!(!value.is_negative());
        u32::try_from(value.bits()).unwrap().max(1)
    } else if value.is_negative() {
        let magnitude_minus_one = -value - 1u32;
        u32::try_from(magnitude_minus_one.bits()).unwrap() + 1
    } else {
        u32::try_from(value.bits()).unwrap() + 1
    }
}

/// Returns true if `value` fits in the `target` integer type. Range is
/// `[-2^(bits-1), 2^(bits-1) - 1]` for signed and `[0, 2^bits - 1]` for
/// unsigned.
pub(crate) fn integer_literal_fits_in(value: &BigInt, target: IntegerType) -> bool {
    if !target.is_signed && value.is_negative() {
        return false;
    }
    integer_bits_required(value, target.is_signed) <= target.bits
}

/// Whether `value` converts to the `target` fixed-point type without
/// truncation: scaled by `10^decimal_places`, it must be an integer within
/// `bits`.
pub(crate) fn literal_fits_in_fixed_point(value: &Number, target: &FixedPointNumberType) -> bool {
    let scaled =
        value.to_rational() * BigRational::from(BigInt::from(10u32).pow(target.decimal_places));
    scaled.is_integer()
        && integer_literal_fits_in(
            &scaled.to_integer(),
            IntegerType {
                is_signed: target.is_signed,
                bits: target.bits,
            },
        )
}

/// Returns true if every value of the `source` integer type fits in the
/// `target` fixed-point type, ie. both ends of its range do.
pub(crate) fn integer_type_fits_in_fixed_point(
    source: IntegerType,
    target: &FixedPointNumberType,
) -> bool {
    let IntegerType { is_signed, bits } = source;
    let max = (BigInt::one() << (bits - u32::from(is_signed))) - 1u32;
    let min = if is_signed {
        -(BigInt::one() << (bits - 1))
    } else {
        BigInt::zero()
    };
    [min, max]
        .into_iter()
        .all(|value| literal_fits_in_fixed_point(&Number::Integer(value), target))
}

/// Whether `value` is within the range a Solidity integer type can hold. Those
/// are at most 256 bits wide, so a larger value is out of range.
pub(crate) fn within_integer_range(value: &BigInt) -> bool {
    integer_bits_required(value, value.is_negative()) <= 256
}

/// Returns true if the rational `value` lies within the range of the `target`
/// integer type.
pub(crate) fn rational_literal_fits_in(value: &BigRational, target: IntegerType) -> bool {
    integer_literal_fits_in(&value.floor().to_integer(), target)
        && integer_literal_fits_in(&value.ceil().to_integer(), target)
}

pub(crate) fn smallest_integer_type_to_fit(value: &BigInt) -> Option<Type> {
    let is_signed = value.is_negative();
    let bits = integer_bits_required(value, is_signed);

    if bits > 256 {
        // TODO(validation) SDR[1740]: the integers don't fit in the EVM. Only a
        // conditional branch reports this so far, as `LiteralTooLarge`.
        return None;
    }
    let bits = bits.next_multiple_of(8).max(8);
    Some(Type::Integer(IntegerType { is_signed, bits }))
}

/// Returns the smallest fixed-point type that holds `value`.
///
/// For rationals with a finite decimal expansion (`q = 2^a * 5^b` in
/// lowest terms) the natural precision `max(a, b)` gives an exact
/// representation; that's what we pick when it doesn't exceed 80 and the
/// scaled value still fits in 256 bits — so `1/2` becomes `ufixed8x1`,
/// `1/4` becomes `ufixed8x2`, `6/5` becomes `ufixed8x1`, etc.
///
/// Otherwise — periodic fractional part, natural precision over 80, or
/// natural precision yielding a scaled value over 256 bits — we truncate
/// at the largest precision `N` in `[0, 80]` that keeps
/// `floor(|p| * 10^N / q)` within the chosen 256-bit range (`2^256 - 1`
/// unsigned, `2^255` signed). `M` is then the smallest multiple of 8 in
/// `[8, 256]` that holds the scaled value. Returns `None` only when the
/// integer part alone overflows the range, since for any rational a
/// low-enough `N` (down to 0) would otherwise let it fit.
pub(crate) fn smallest_fixed_point_type_to_fit(value: &BigRational) -> Option<Type> {
    const MAX_DECIMAL_PLACES: u32 = 80;

    let is_signed = value.is_negative();
    let numerator_magnitude = value.numer().abs();
    // `BigRational` normalises to a positive denominator, so `denom()` is
    // always > 0 and carries no sign information.
    let denominator = value.denom();

    // Maximum scaled magnitude that fits in 256 bits with the chosen
    // signedness: `2^255` for signed (reachable by `INT256_MIN`), and
    // `2^256 - 1` for unsigned.
    let max_magnitude = if is_signed {
        BigInt::from(1u32) << 255
    } else {
        (BigInt::from(1u32) << 256) - BigInt::from(1u32)
    };

    if &numerator_magnitude / denominator > max_magnitude {
        return None;
    }

    // Factor the denominator as `2^a * 5^b * r`. The natural precision of
    // an exact representation is `max(a, b)`; if `r > 1` the rational has
    // a periodic fractional part and no exact representation exists.
    let five = BigInt::from(5u32);
    let mut remaining_denominator = denominator.clone();
    let factors_of_two: u32 = remaining_denominator
        .trailing_zeros()
        .unwrap_or(0)
        .try_into()
        .unwrap();
    remaining_denominator >>= factors_of_two;
    let mut factors_of_five: u32 = 0;
    while remaining_denominator.is_multiple_of(&five) {
        remaining_denominator /= &five;
        factors_of_five += 1;
    }
    let has_finite_expansion = remaining_denominator.is_one();
    let natural_decimal_places = factors_of_two.max(factors_of_five);

    // The scaled magnitude `floor(|p| * 10^d / q)` fits the 256-bit range
    // iff `|p| * 10^d < (max_magnitude + 1) * q`; both the fast path and
    // the binary-search probe below use this `threshold` comparison.
    let threshold = (max_magnitude + BigInt::from(1u32)) * denominator;

    let build_result = |scaled_magnitude: BigInt, decimal_places: u32| -> Type {
        let scaled = if is_signed {
            -scaled_magnitude
        } else {
            scaled_magnitude
        };
        let bits = integer_bits_required(&scaled, is_signed);
        debug_assert!(bits <= 256, "scaled value must fit 256 bits at this point");
        let bits = bits.next_multiple_of(8).max(8);
        Type::FixedPointNumber(FixedPointNumberType {
            is_signed,
            bits,
            decimal_places,
        })
    };

    // Fast path: a finite expansion whose natural precision is within the
    // 80-place cap and whose scaled magnitude already fits — the common
    // shape for typical decimal literals (`1/2`, `1/4`, `1.2`, …). One
    // `pow` + multiply + compare here saves the binary search's ~7 probes.
    if has_finite_expansion && natural_decimal_places <= MAX_DECIMAL_PLACES {
        let scaled_numerator =
            &numerator_magnitude * BigInt::from(10u32).pow(natural_decimal_places);
        if scaled_numerator < threshold {
            return Some(build_result(
                scaled_numerator / denominator,
                natural_decimal_places,
            ));
        }
    }

    // Slow path: truncate at the largest precision in `[0, MAX_DECIMAL_PLACES]`
    // whose scaled magnitude still fits. Reached when the rational is
    // periodic, when its natural precision exceeds 80 places, or when its
    // natural precision yields a scaled value over 256 bits.
    let mut lower_bound: u32 = 0;
    let mut upper_bound: u32 = MAX_DECIMAL_PLACES;
    while lower_bound < upper_bound {
        let midpoint = lower_bound + (upper_bound - lower_bound).div_ceil(2);
        if &numerator_magnitude * BigInt::from(10u32).pow(midpoint) < threshold {
            lower_bound = midpoint;
        } else {
            upper_bound = midpoint - 1;
        }
    }
    let decimal_places = lower_bound;

    let scaled_magnitude =
        &numerator_magnitude * BigInt::from(10u32).pow(decimal_places) / denominator;
    Some(build_result(scaled_magnitude, decimal_places))
}

#[cfg(test)]
mod tests {
    use num_bigint::BigInt;
    use num_rational::BigRational;

    use super::{Number, Type, rational_literal_fits_in, smallest_fixed_point_type_to_fit};
    use crate::types::{FixedPointNumberType, IntegerType};

    fn integer(value: i64) -> Number {
        Number::Integer(BigInt::from(value))
    }

    fn rational(numerator: i64, denominator: i64) -> Number {
        Number::Rational(BigRational::new(
            BigInt::from(numerator),
            BigInt::from(denominator),
        ))
    }

    fn decimal(literal: &str) -> Option<Number> {
        Number::from_decimal_literal(literal)
    }

    #[test]
    fn parses_decimal_literals() {
        assert_eq!(decimal("1_000"), Some(integer(1000)));
        assert_eq!(decimal("1.5e3"), Some(integer(1500)));
        assert_eq!(decimal("2E-4"), Some(rational(1, 5000)));
        assert_eq!(decimal("1.5"), Some(rational(3, 2)));
        assert_eq!(
            decimal("2.5").map(|number| number.with_unit(&BigInt::from(1000))),
            Some(integer(2500))
        );
    }

    /// `0E...` is zero without computing `10^exponent`, however large, and
    /// even beyond the `i32` limit.
    #[test]
    fn zero_with_any_exponent_is_zero() {
        assert_eq!(decimal("0E123456789"), Some(integer(0)));
        assert_eq!(decimal("0.0e-123456789"), Some(integer(0)));
        assert_eq!(decimal("0e2147483648"), Some(integer(0)));
    }

    /// The limits on a literal: its value fits in 4096 bits, and
    /// its exponent in an `i32`. Neither is computed when it doesn't.
    #[test]
    fn rejects_decimal_literals_beyond_the_limits() {
        // 10^1233 takes 4096 bits; 10^1234 doesn't fit.
        assert!(decimal("1E1233").is_some());
        assert!(decimal("1E1234").is_none());
        assert!(decimal("1E-1233").is_some());
        assert!(decimal("1E-1234").is_none());
        assert!(decimal("1E123456789").is_none());
        assert!(decimal("1E-2147483648").is_none());

        // A fractional mantissa is checked in its reduced form: the numerator
        // of 3/2 against a positive exponent, the denominator of 1/2 against a
        // negative one.
        assert!(decimal("1.5e1232").is_some());
        assert!(decimal("1.5e1233").is_none());
        assert!(decimal("0.5e-1233").is_none());

        // The unit applies after the check.
        assert_eq!(
            decimal("1e1233").map(|number| number.with_unit(&BigInt::from(10u64.pow(18)))),
            Some(Number::Integer(BigInt::from(10u32).pow(1251)))
        );

        // Without an exponent, nothing is checked.
        let digits = "9".repeat(1300);
        assert!(decimal(&digits).is_some());
        assert!(decimal(&format!("{digits}e0")).is_some());
    }

    /// Beyond `i32`, an exponent is invalid whatever the precision.
    #[test]
    fn rejects_exponents_beyond_i32() {
        assert!(decimal("1e2147483648").is_none());
        assert!(decimal("1e-2147483649").is_none());
    }

    #[test]
    fn pow_to_zero() {
        // Any base raised to zero is one, a fraction included.
        assert_eq!(integer(5).pow(&integer(0)), Some(integer(1)));
        assert_eq!(rational(1, 2).pow(&integer(0)), Some(integer(1)));
    }

    #[test]
    fn pow_of_zero_one_and_minus_one() {
        // Zero, one and minus one raise to any exponent, negative or beyond
        // 32 bits.
        let huge = Number::Integer(BigInt::from(u64::from(u32::MAX) + 1));
        assert_eq!(integer(0).pow(&integer(-1)), Some(integer(0)));
        assert_eq!(integer(0).pow(&huge), Some(integer(0)));
        assert_eq!(integer(1).pow(&huge), Some(integer(1)));
        assert_eq!(integer(-1).pow(&huge), Some(integer(1)));
        assert_eq!(integer(-1).pow(&integer(-3)), Some(integer(-1)));
        // The exponent must still be whole.
        assert_eq!(integer(1).pow(&rational(1, 2)), None);
    }

    #[test]
    fn pow_of_other_bases() {
        // Any other base takes an exponent within 32 bits, and a negative one
        // inverts the result.
        let huge = Number::Integer(BigInt::from(u64::from(u32::MAX) + 1));
        assert_eq!(integer(2).pow(&huge), None);
        assert_eq!(integer(2).pow(&integer(-2)), Some(rational(1, 4)));
        // The exponent must be whole, even when the result would be (`4 ** 0.5`).
        assert_eq!(integer(4).pow(&rational(1, 2)), None);
    }

    #[test]
    fn rem_on_rationals() {
        assert_eq!(integer(5).rem(&integer(3)), Some(integer(2)));
        // Integer modulo follows the dividend's sign.
        assert_eq!(integer(-7).rem(&integer(3)), Some(integer(-1)));
        // 5.5 % 2 = 1.5
        assert_eq!(rational(11, 2).rem(&integer(2)), Some(rational(3, 2)));
        // 7 % 2.5 = 2 (integer-valued, collapses to Integer)
        assert_eq!(integer(7).rem(&rational(5, 2)), Some(integer(2)));
        // 8.5 % 1.5 = 1
        assert_eq!(rational(17, 2).rem(&rational(3, 2)), Some(integer(1)));
        // Sign follows the dividend, not the divisor.
        assert_eq!(rational(-11, 2).rem(&integer(2)), Some(rational(-3, 2)));
        assert_eq!(rational(11, 2).rem(&integer(-2)), Some(rational(3, 2)));
        // (1/3) % (1/10) = 1/30
        assert_eq!(rational(1, 3).rem(&rational(1, 10)), Some(rational(1, 30)));
        // Division by zero is rejected for both integer and rational divisors.
        assert_eq!(integer(5).rem(&integer(0)), None);
        assert_eq!(rational(11, 2).rem(&integer(0)), None);
    }

    #[test]
    fn rational_literal_fits_in_rejects_out_of_range_before_truncation() {
        // 255.9 truncates toward zero to the in-range 255, but the rational
        // exceeds uint8's max, so it must be rejected — the range check happens
        // before truncation.
        let over_max = BigRational::new(BigInt::from(2559), BigInt::from(10));
        assert!(!rational_literal_fits_in(
            &over_max,
            IntegerType {
                is_signed: false,
                bits: 8
            }
        ));

        // An in-range fraction is accepted (it truncates toward zero afterwards).
        let in_range = BigRational::new(BigInt::from(1), BigInt::from(2));
        assert!(rational_literal_fits_in(
            &in_range,
            IntegerType {
                is_signed: false,
                bits: 8
            }
        ));

        // Below uint8's min (negative): rejected even though its ceil is 0.
        let below_zero = BigRational::new(BigInt::from(-1), BigInt::from(2));
        assert!(!rational_literal_fits_in(
            &below_zero,
            IntegerType {
                is_signed: false,
                bits: 8
            }
        ));
        // But -0.5 is within int8's range, so signed accepts it.
        assert!(rational_literal_fits_in(
            &below_zero,
            IntegerType {
                is_signed: true,
                bits: 8
            }
        ));

        // Signed lower bound: -128.5 truncates toward zero to the in-range -128,
        // but the rational is below int8's min, so it is rejected.
        let under_min = BigRational::new(BigInt::from(-1285), BigInt::from(10));
        assert!(!rational_literal_fits_in(
            &under_min,
            IntegerType {
                is_signed: true,
                bits: 8
            }
        ));
    }

    #[test]
    fn display_abbreviates_long_integers() {
        assert_eq!(integer(-7).to_string(), "int_const -7");
        // 10^40 has 41 digits, over the 32-digit limit.
        assert_eq!(
            Number::Integer(pow10(40)).to_string(),
            "int_const 1000...(33 digits omitted)...0000"
        );
    }

    #[test]
    fn display_renders_rationals_as_fractions() {
        assert_eq!(rational(5, 2).to_string(), "rational_const 5 / 2");
        // The sign lives on the numerator.
        assert_eq!(rational(-1, 3).to_string(), "rational_const -1 / 3");
        // The fraction is normalised.
        assert_eq!(rational(2, 6).to_string(), "rational_const 1 / 3");
        // A huge numerator is abbreviated like an integer.
        assert_eq!(
            Number::Rational(BigRational::new(pow10(40) + 1, BigInt::from(2))).to_string(),
            "rational_const 1000...(33 digits omitted)...0001 / 2"
        );
    }

    fn fit(numerator: BigInt, denominator: BigInt) -> Option<FixedPointNumberType> {
        match smallest_fixed_point_type_to_fit(&BigRational::new(numerator, denominator))? {
            Type::FixedPointNumber(inner) => Some(inner),
            other => panic!("expected FixedPointNumber, got {other:?}"),
        }
    }

    fn unsigned_fixed(bits: u32, decimal_places: u32) -> FixedPointNumberType {
        FixedPointNumberType {
            is_signed: false,
            bits,
            decimal_places,
        }
    }

    fn signed_fixed(bits: u32, decimal_places: u32) -> FixedPointNumberType {
        FixedPointNumberType {
            is_signed: true,
            bits,
            decimal_places,
        }
    }

    fn pow2(exponent: u32) -> BigInt {
        BigInt::from(2u32).pow(exponent)
    }

    fn pow10(exponent: u32) -> BigInt {
        BigInt::from(10u32).pow(exponent)
    }

    // 1/2 = 0.5: terminating, denom = 2^1, natural d = 1. Scaled = 5
    // (3 bits, rounded to M = 8).
    #[test]
    fn terminating_one_half() {
        assert_eq!(
            fit(BigInt::from(1u32), BigInt::from(2u32)),
            Some(unsigned_fixed(8, 1)),
        );
    }

    // 1/4 = 0.25: terminating, denom = 2^2, natural d = 2. Scaled = 25
    // (5 bits → M = 8).
    #[test]
    fn terminating_one_quarter() {
        assert_eq!(
            fit(BigInt::from(1u32), BigInt::from(4u32)),
            Some(unsigned_fixed(8, 2)),
        );
    }

    // 6/5 = 1.2: terminating, denom = 5^1, natural d = 1. Scaled = 12
    // (4 bits → M = 8).
    #[test]
    fn terminating_one_point_two() {
        assert_eq!(
            fit(BigInt::from(6u32), BigInt::from(5u32)),
            Some(unsigned_fixed(8, 1)),
        );
    }

    // -1/2: terminating negative — natural d = 1, scaled = -5
    // (signed bits required = 4 → M = 8).
    #[test]
    fn terminating_signed_negative_one_half() {
        assert_eq!(
            fit(-BigInt::from(1u32), BigInt::from(2u32)),
            Some(signed_fixed(8, 1)),
        );
    }

    // 1/3: periodic — algorithm falls back to truncation, maximising d
    // within the unsigned 256-bit range. d = 77 since `10^77 / 3` fits
    // but `10^78 / 3` would not.
    #[test]
    fn non_terminating_one_third_truncates() {
        assert_eq!(
            fit(BigInt::from(1u32), BigInt::from(3u32)),
            Some(unsigned_fixed(256, 77)),
        );
    }

    // -1/3: signed variant of the truncation case. The signed bound
    // `2^255` still admits d = 77 (`10^77 / 3 ≈ 3.33 * 10^76 < 2^255`).
    #[test]
    fn non_terminating_signed_negative_one_third_truncates() {
        assert_eq!(
            fit(-BigInt::from(1u32), BigInt::from(3u32)),
            Some(signed_fixed(256, 77)),
        );
    }

    // (2^256 - 1) / 2: terminating with natural d = 1, but the scaled
    // value `5 * (2^256 - 1)` overflows 256 bits. Falls back to d = 0
    // (which truncates the .5 fractional part).
    #[test]
    fn terminating_natural_precision_overflows_falls_back_to_truncation() {
        let numerator = pow2(256) - BigInt::from(1u32);
        assert_eq!(
            fit(numerator, BigInt::from(2u32)),
            Some(unsigned_fixed(256, 0)),
        );
    }

    // 5 / 10^80: terminating, reduces to `1 / (2^80 * 5^79)`, natural
    // d = 80. Scaled = 5, fits in the smallest M = 8.
    #[test]
    fn terminating_natural_precision_at_maximum() {
        assert_eq!(
            fit(BigInt::from(5u32), pow10(80)),
            Some(unsigned_fixed(8, 80)),
        );
    }

    // 1 / 10^100: natural d = 100 exceeds the 80-place cap, so we
    // truncate. At d = 80 the scaled magnitude floors to 0.
    #[test]
    fn terminating_natural_precision_over_cap_truncates_to_zero() {
        assert_eq!(
            fit(BigInt::from(1u32), pow10(100)),
            Some(unsigned_fixed(8, 80)),
        );
    }

    // 2^260 / 3: integer part alone exceeds `2^256 - 1`, so no unsigned
    // fixed-point type can hold this value.
    #[test]
    fn unsigned_integer_part_overflows() {
        assert_eq!(fit(pow2(260), BigInt::from(3u32)), None);
    }

    // -2^257 / 3: signed bound is `2^255`, but `|2^257 / 3| ≈ 7.7 * 10^76`
    // overflows it. The same magnitude as a positive value would fit
    // unsigned, but signedness is fixed by the negative sign.
    #[test]
    fn signed_integer_part_overflows() {
        assert_eq!(fit(-pow2(257), BigInt::from(3u32)), None);
    }
}
