//! A command's typed arguments: the reference's `ChatCommandArgs.h`, `ChatCommandHelpers.h` and the
//! `Tail` tag of `ChatCommandTags.h`.
//!
//! AzerothCore (`src/server/game/Chat/ChatCommands/` at 30a36ec4d): a handler declares its arguments as
//! its parameter types, and `CommandInvoker` fills them from the line by asking each type to consume a
//! piece (`ArgInfo<T>::TryConsume`), in order (`ConsumeFromOffset` / `MultiConsumer`,
//! `ChatCommand.h:55-111`). Each step has three outcomes (`ChatCommandResult`,
//! `ChatCommandHelpers.h:99-121`): the rest of the line, a specific error a person reads, or a
//! generic failure that makes the tree print the command's usage. An `Optional<T>` is tried with the
//! value and then without it, and when both fail with a message both messages are given. The whole
//! line must be consumed.
//!
//! Here a handler's arguments are one tuple, `(A,)`, `(A, B)` and so on, and each element implements
//! [`Arg`]. **Ported thin:** numbers, `String` (one word), [`Tail`] and `Option` of each. The game
//! lookups (`AchievementEntry`, `ItemTemplate`, `SpellInfo`, `Quest`, `GameTele`), `Hyperlink`,
//! `Variant`, `ExactSequence`, `QuotedString`, `PlayerIdentifier` and `AccountIdentifier` arrive with
//! the first command that takes one.

use crate::chat::language;

/// The reference's separator (`COMMAND_DELIMITER`, `ChatCommandHelpers.h:37`).
pub const COMMAND_DELIMITER: char = ' ';

/// Split a line into its first token and the rest, the rest starting at its first non-separator
/// (`tokenize`, `ChatCommandHelpers.h:54-67`).
pub fn tokenize(args: &str) -> (&str, &str) {
    match args.find(COMMAND_DELIMITER) {
        Some(at) => {
            let tail = args[at..].trim_start_matches(COMMAND_DELIMITER);
            (&args[..at], tail)
        }
        None => (args, ""),
    }
}

/// Why a piece could not be consumed: `None` is the generic failure that prints usage, `Some` the
/// specific error a person reads (`ChatCommandResult`'s `monostate` and `std::string`).
pub type Failure = Option<String>;

/// One value a handler takes, consumed from the front of what is left of the line.
///
/// `consume_then` takes the rest of the arguments as `rest`, because an `Option` has to try the rest
/// both with and without its own value (`MultiConsumer<..., Optional<T>, ...>`, `ChatCommand.h:71-100`).
pub trait Arg: Sized {
    /// Consume this value, then hand what is left to `rest`.
    fn consume_then<R>(
        args: &str,
        rest: &dyn Fn(&str) -> Result<R, Failure>,
    ) -> Result<(Self, R), Failure>;
}

/// A value taken from the line in one piece (`ArgInfo<T>::TryConsume`).
pub trait ArgInfo: Sized {
    /// The value and what is left after it.
    fn try_consume(args: &str) -> Result<(Self, &str), Failure>;
}

/// The rest of the line, as it is (`Acore::ChatCommands::Tail`, `ChatCommandTags.h:111-122`): it
/// consumes everything, empty included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tail(pub String);

impl Tail {
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl ArgInfo for Tail {
    fn try_consume(args: &str) -> Result<(Self, &str), Failure> {
        Ok((Tail(args.to_string()), ""))
    }
}

impl ArgInfo for String {
    /// One word (`ArgInfo<std::string_view>`, `ChatCommandArgs.h:77-87`).
    fn try_consume(args: &str) -> Result<(Self, &str), Failure> {
        let (token, tail) = tokenize(args);
        if token.is_empty() {
            return Err(None);
        }
        Ok((token.to_string(), tail))
    }
}

/// Parse an integer as `StringTo<T>(token, 0)` does (`StringConvert.h:40-79`): `0x` is hexadecimal,
/// `0b` binary, anything else decimal, and the whole token must be the number. `from_chars` takes a
/// leading `-` and no `+`.
fn integer<T: TryFrom<i128>>(token: &str) -> Option<T> {
    let (negative, digits) = match token.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, token),
    };
    let lower = digits.to_ascii_lowercase();
    let (radix, digits) = if let Some(rest) = lower.strip_prefix("0x") {
        (16, rest.to_string())
    } else if let Some(rest) = lower.strip_prefix("0b") {
        (2, rest.to_string())
    } else {
        (10, lower)
    };
    if digits.is_empty() || digits.starts_with('+') || digits.starts_with('-') {
        return None;
    }
    let magnitude = i128::from_str_radix(&digits, radix).ok()?;
    T::try_from(if negative { -magnitude } else { magnitude }).ok()
}

macro_rules! integer_arg {
    ($($type:ty => $name:literal),* $(,)?) => {$(
        impl ArgInfo for $type {
            /// A number (`ArgInfo<T>` for integral types, `ChatCommandArgs.h:52-75`).
            fn try_consume(args: &str) -> Result<(Self, &str), Failure> {
                let (token, tail) = tokenize(args);
                if token.is_empty() {
                    return Err(None);
                }
                match integer::<$type>(token) {
                    Some(value) => Ok((value, tail)),
                    None => Err(Some(language::format(
                        language::LANG_CMDPARSER_STRING_VALUE_INVALID,
                        &[&token, &$name],
                    ))),
                }
            }
        }
    )*};
}

integer_arg!(i8 => "int8", u8 => "uint8", i16 => "int16", u16 => "uint16", i32 => "int32", u32 => "uint32", i64 => "int64", u64 => "uint64");

macro_rules! float_arg {
    ($($type:ty => $name:literal),* $(,)?) => {$(
        impl ArgInfo for $type {
            /// A number, refused when it is not finite (`ChatCommandArgs.h:66-70`).
            fn try_consume(args: &str) -> Result<(Self, &str), Failure> {
                let (token, tail) = tokenize(args);
                if token.is_empty() {
                    return Err(None);
                }
                match token.parse::<$type>() {
                    Ok(value) if value.is_finite() && !token.starts_with('+') => Ok((value, tail)),
                    _ => Err(Some(language::format(
                        language::LANG_CMDPARSER_STRING_VALUE_INVALID,
                        &[&token, &$name],
                    ))),
                }
            }
        }
    )*};
}

float_arg!(f32 => "float", f64 => "double");

macro_rules! arg {
    ($($type:ty),* $(,)?) => {$(
        impl Arg for $type {
            fn consume_then<R>(args: &str, rest: &dyn Fn(&str) -> Result<R, Failure>) -> Result<(Self, R), Failure> {
                let (value, tail) = <$type as ArgInfo>::try_consume(args)?;
                Ok((value, rest(tail)?))
            }
        }

        impl Arg for Option<$type> {
            /// Tried with the value, then without it; two messages are both given
            /// (`ChatCommand.h:71-100`).
            fn consume_then<R>(args: &str, rest: &dyn Fn(&str) -> Result<R, Failure>) -> Result<(Self, R), Failure> {
                let with = <$type as ArgInfo>::try_consume(args)
                    .and_then(|(value, tail)| Ok((Some(value), rest(tail)?)));
                let first = match with {
                    Ok(found) => return Ok(found),
                    Err(failure) => failure,
                };
                let second = match rest(args) {
                    Ok(found) => return Ok((None, found)),
                    Err(failure) => failure,
                };
                Err(match (first, second) {
                    (Some(first), Some(second)) => Some(format!(
                        "{} \"{}\"\n{} \"{}\"",
                        language::LANG_CMDPARSER_EITHER,
                        second,
                        language::LANG_CMDPARSER_OR,
                        first
                    )),
                    (Some(first), None) => Some(first),
                    (None, second) => second,
                })
            }
        }
    )*};
}

arg!(i8, u8, i16, u16, i32, u32, i64, u64, f32, f64, String, Tail);

/// The end of the arguments: the whole line must have been consumed (`ConsumeFromOffset`,
/// `ChatCommand.h:103-111`).
fn end(args: &str) -> Result<(), Failure> {
    if args.is_empty() { Ok(()) } else { Err(None) }
}

/// A handler's whole argument list.
pub trait Arguments: Sized {
    /// Fill the list from the line, consuming all of it.
    fn consume(args: &str) -> Result<Self, Failure>;
}

impl Arguments for () {
    fn consume(args: &str) -> Result<Self, Failure> {
        end(args)
    }
}

impl<A: Arg> Arguments for (A,) {
    fn consume(args: &str) -> Result<Self, Failure> {
        A::consume_then(args, &end).map(|(a, ())| (a,))
    }
}

impl<A: Arg, B: Arg> Arguments for (A, B) {
    fn consume(args: &str) -> Result<Self, Failure> {
        A::consume_then(args, &|tail| B::consume_then(tail, &end)).map(|(a, (b, ()))| (a, b))
    }
}

impl<A: Arg, B: Arg, C: Arg> Arguments for (A, B, C) {
    fn consume(args: &str) -> Result<Self, Failure> {
        A::consume_then(args, &|tail| {
            B::consume_then(tail, &|tail| C::consume_then(tail, &end))
        })
        .map(|(a, (b, (c, ())))| (a, b, c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_ends_at_the_separator_and_the_rest_starts_after_the_run() {
        assert_eq!(tokenize("modify  hp 5"), ("modify", "hp 5"));
        assert_eq!(tokenize("hp"), ("hp", ""));
    }

    #[test]
    fn numbers_are_read_as_the_reference_reads_them() {
        assert_eq!(<(i32,)>::consume("500"), Ok((500,)));
        assert_eq!(<(i32,)>::consume("-5"), Ok((-5,)));
        assert_eq!(<(u32,)>::consume("0x10"), Ok((16,)));
        assert_eq!(<(u32,)>::consume("0b101"), Ok((5,)));
        assert_eq!(
            <(i32,)>::consume("+5"),
            Err(Some("Value '+5' is not valid for type int32.".into()))
        );
        assert_eq!(
            <(u32,)>::consume("-1"),
            Err(Some("Value '-1' is not valid for type uint32.".into()))
        );
        assert_eq!(<(i32,)>::consume(""), Err(None));
        assert_eq!(
            <(f32,)>::consume("inf"),
            Err(Some("Value 'inf' is not valid for type float.".into()))
        );
    }

    #[test]
    fn the_whole_line_must_be_consumed() {
        assert_eq!(<(i32,)>::consume("5 6"), Err(None));
        assert_eq!(<()>::consume("x"), Err(None));
        assert_eq!(<(i32, i32)>::consume("5 6"), Ok((5, 6)));
    }

    #[test]
    fn an_optional_value_is_tried_with_and_without() {
        assert_eq!(
            <(Option<u32>, String)>::consume("7 ascalon"),
            Ok((Some(7), "ascalon".into()))
        );
        assert_eq!(
            <(Option<u32>, String)>::consume("ascalon"),
            Ok((None, "ascalon".into()))
        );
        assert_eq!(<(Option<u32>,)>::consume(""), Ok((None,)));
        assert_eq!(
            <(Option<u32>, u32)>::consume("x"),
            Err(Some("Either: \"Value 'x' is not valid for type uint32.\"\nOr:     \"Value 'x' is not valid for type uint32.\"".into()))
        );
    }

    #[test]
    fn a_tail_takes_the_rest_as_it_is() {
        assert_eq!(
            <(Tail,)>::consume("great temple of balthazar"),
            Ok((Tail("great temple of balthazar".into()),))
        );
        assert_eq!(<(Tail,)>::consume(""), Ok((Tail(String::new()),)));
    }
}
