use std::path::Path;
use std::{env, fs};

use super::day::Day;

fn read_file_base(filepath: impl AsRef<Path>) -> String {
    let f = fs::read_to_string(&filepath);
    f.unwrap_or_else(|error| {
        panic!(
            "Error reading file \"{}\": {:?}",
            filepath.as_ref().to_str().unwrap(),
            error
        )
    })
}

fn read_data_file(folder: &str, file_name: &str) -> String {
    let cwd = env::current_dir().unwrap();
    let filepath = cwd.join("data").join(folder).join(file_name);

    read_file_base(filepath)
}

/// Reads `data/inputs/<day>.txt` to a string.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_inputs(day: &Day) -> String {
    read_data_file("inputs", &format!("{}.txt", day))
}

/// Reads `data/examples/<day>.txt` to a string.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_examples(day: &Day) -> String {
    read_data_file("examples", &format!("{}.txt", day))
}

/// Reads `data/examples/<day>-<part>.txt` to a string, e.g. `01-2.txt`.
/// # Panics
///
/// if the file does not exist or cannot be read.
#[must_use]
pub fn read_file_examples_part(day: &Day, part: u8) -> String {
    read_data_file("examples", &format!("{}-{}.txt", day, part))
}

#[macro_export]
macro_rules! solution {
    () => {
        $crate::solution!($crate::PartSolution::None, $crate::PartSolution::None);
    };
    ($solution_1:expr) => {
        $crate::solution!($solution_1, $crate::PartSolution::None);
    };
    ($solution_1:expr, $solution_2:expr) => {
        /// The current day.
        static DAY: std::sync::LazyLock<$crate::day::Day> = std::sync::LazyLock::new(|| {
            use std::path::Path;

            let path = Path::new(file!());
            let file_stem = path
                .file_stem()
                .expect("No stem found")
                .to_str()
                .expect("Invalid str");

            std::str::FromStr::from_str(file_stem).expect("Could not convert input to Day")
        });

        fn main() {
            let input = $crate::solution::read_file_inputs(&DAY);

            let s = Solution {};

            $crate::__private::assert_eq!(
                $crate::PartSolution::from($solution_1),
                $crate::Parts::part_1(&s, &input)
            );

            $crate::__private::assert_eq!(
                $crate::PartSolution::from($solution_2),
                $crate::Parts::part_2(&s, &input)
            );
        }

        pub struct Solution {}
    };
}
