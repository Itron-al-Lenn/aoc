use std::{fmt::Debug, str::FromStr};

pub trait Parse: Sized {
    type Map<T>;

    fn map_leaves<T>(&self, f: &mut impl FnMut(&str) -> T) -> Self::Map<T>;

    fn by_line(&self) -> Self::Map<Vec<String>> {
        self.map_leaves(&mut |s| s.lines().map(String::from).collect())
    }

    fn by_block(&self) -> Self::Map<Vec<String>> {
        self.map_leaves(&mut |s| s.split("\n\n").map(String::from).collect())
    }

    fn by_char(&self) -> Self::Map<Vec<char>> {
        self.map_leaves(&mut |s| s.chars().collect())
    }

    fn by_byte(&self) -> Self::Map<Vec<u8>> {
        self.map_leaves(&mut |s| s.bytes().collect())
    }

    fn by_word(&self) -> Self::Map<Vec<String>> {
        self.map_leaves(&mut |s| s.split_whitespace().map(String::from).collect())
    }

    fn parse_as<F: FromStr>(&self) -> Self::Map<F>
    where
        F::Err: Debug,
    {
        self.map_leaves(&mut |s| {
            s.trim()
                .parse()
                .unwrap_or_else(|e| panic!("Cannot parse {s:?}: {e:?}"))
        })
    }

    fn as_int(&self) -> Self::Map<i64> {
        self.parse_as()
    }

    fn as_digits(&self) -> Self::Map<Vec<i64>> {
        self.map_leaves(&mut |s| {
            s.chars()
                .filter_map(|c| c.to_digit(10))
                .map(i64::from)
                .collect()
        })
    }
}

impl Parse for String {
    type Map<T> = T;

    fn map_leaves<T>(&self, f: &mut impl FnMut(&str) -> T) -> Self::Map<T> {
        f(self)
    }
}

impl Parse for &str {
    type Map<T> = T;

    fn map_leaves<T>(&self, f: &mut impl FnMut(&str) -> T) -> Self::Map<T> {
        f(self)
    }
}

impl<T: Parse> Parse for Vec<T> {
    type Map<U> = Vec<T::Map<U>>;

    fn map_leaves<U>(&self, f: &mut impl FnMut(&str) -> U) -> Self::Map<U> {
        self.iter().map(|t| t.map_leaves(&mut *f)).collect()
    }
}
