use std::{
    fmt::Display,
    fs, io,
    marker::PhantomData,
    path::{Path, PathBuf},
    time::Instant,
};

use crate::utils::sealed::Sealed;

#[derive(Clone)]
pub enum Section {
    Example,
    Official,
}

impl Copy for Section {}

impl Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Example => "example",
            Self::Official => "official",
        };

        f.write_str(s)
    }
}

mod sealed {
    pub trait Sealed {}
}

pub struct FirstPart;
pub struct SecondPart;

impl sealed::Sealed for FirstPart {}
impl sealed::Sealed for SecondPart {}

pub trait Part: Sealed {
    fn get_dir() -> &'static str;
}
impl Part for FirstPart {
    fn get_dir() -> &'static str {
        "first"
    }
}
impl Part for SecondPart {
    fn get_dir() -> &'static str {
        "second"
    }
}

pub struct Challenge<const Y: u16, const D: u8, P: Part> {
    _part: PhantomData<P>,
}

impl<const Y: u16, const D: u8, P: Part> Challenge<Y, D, P> {
    fn get_path(section: Section) -> PathBuf {
        Path::new("challenges")
            .join(Y.to_string())
            .join(format!("{:0>2}", D))
            .join(section.to_string())
    }

    pub fn load_input(section: Section) -> io::Result<String> {
        let path = Self::get_path(section).join("input.txt");
        Self::load_file_clean(&path)
    }

    pub fn load_output(section: Section) -> io::Result<String> {
        let path = Self::get_path(section)
            .join(P::get_dir())
            .join("output.txt");
        Self::load_file_clean(&path)
    }

    fn load_file_clean(path: &Path) -> io::Result<String> {
        let content = fs::read_to_string(path)?;
        let result = content.trim().to_owned();
        Ok(result)
    }
}

pub trait Solution {
    fn solve(input: &str) -> String;
}

type Millis = f32;
impl<const Y: u16, const D: u8, P: Part> Challenge<Y, D, P>
where
    Challenge<Y, D, P>: Solution,
{
    pub fn check(section: Section) -> io::Result<(bool, Millis)> {
        let (solution, millis) = Self::get_solution(section)?;
        let result = solution == Self::load_output(section)?;
        Ok((result, millis))
    }

    pub fn get_solution(section: Section) -> io::Result<(String, Millis)> {
        let input = Self::load_input(section)?;
        let start = Instant::now();
        let solution = Self::solve(&input);
        let duration = start.elapsed();
        Ok((solution, duration.as_secs_f32() * 1000.0))
    }
}
