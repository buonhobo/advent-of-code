use crate::utils::*;

type Color = i8;

fn get_color(value: char) -> Color {
    let color = match value {
        'r' => 5,
        'o' => 0,
        'y' => 1,
        'g' => 2,
        'b' => 3,
        'v' => 4,
        _ => unreachable!(),
    };

    color
}

fn needed_steps(from: Color, to: Color) -> u8 {
    let diff = to - from;
    let rem = diff.rem_euclid(6) as u8;

    match rem {
        0 => 6,
        x => x,
    }
}

impl Solution for Challenge<2026, 2, FirstPart> {
    fn solve(input: &str) -> String {
        let (final_count, _) =
            input
                .chars()
                .map(get_color)
                .fold((0, 5), |(count, current_color), next_color| {
                    (
                        count + needed_steps(current_color, next_color) as u32,
                        next_color,
                    )
                });

        final_count.to_string()
    }
}

impl Solution for Challenge<2026, 2, SecondPart> {
    fn solve(input: &str) -> String {
        let mut counts = vec![0; 6];
        input
            .chars()
            .map(get_color)
            .for_each(|c| counts[c as usize] += 1);

        let mut previous_color = 5; //red
        let mut distance = 0;
        for (current_color, count) in counts
            .into_iter()
            .enumerate()
            .rev()
            .filter(|(_, count)| *count > 0)
        {
            distance += needed_steps(previous_color, current_color as i8) as u32 + (count - 1) * 6;
            previous_color = current_color as i8
        }

        distance.to_string()
    }
}
