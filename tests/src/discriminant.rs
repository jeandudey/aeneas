//@ [fstar] skip
//@ [coq] subdir=misc
use std::mem::discriminant;

pub enum EmptyEnum {}

#[derive(PartialEq)]
pub enum AlertLevel {
    Warning,
    Fatal,
}

#[derive(PartialEq)]
#[repr(u8)]
pub enum AlertLevelU8 {
    Warning = 1,
    Fatal = 2,
}

#[derive(PartialEq)]
pub enum Shape {
    Dot,
    Line(u32),
    Rect { w: u32, h: u32 },
}

#[derive(PartialEq)]
pub enum Either<T> {
    Left(T),
    Right(T),
}

pub fn alert_level_u8_to_u8(x: AlertLevelU8) -> u8 {
    x as u8
}
