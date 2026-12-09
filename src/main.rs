use std::{env, process::ExitCode};

// A slice borrows the inputs: the caller keeps ownership of its strings.
fn sum_numbers(inputs: &[String]) -> Result<u32, String> {
    if inputs.is_empty() {
        return Err("provide at least one whole number".to_owned());
    }

    let mut total = 0_u32;
    for input in inputs {
        let number = input.parse::<u32>().map_err(|_| {
            format!(
                "invalid number {input:?}: expected an integer from 0 to {}",
                u32::MAX
            )
        })?;

        // Checked arithmetic makes overflow an error in both debug and release builds.
        total = total
            .checked_add(number)
            .ok_or_else(|| format!("total exceeds {}", u32::MAX))?;
    }

    Ok(total)
}

fn main() -> ExitCode {
    // Skip the executable name; collect gives this function ownership of the arguments.
    let inputs: Vec<String> = env::args().skip(1).collect();

    match sum_numbers(&inputs) {
        Ok(total) => {
            // inputs is still usable after the function borrowed it.
            println!("Count: {}", inputs.len());
            println!("Total: {total}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("Error: {message}");
            eprintln!("Usage: mld-rust NUMBER [NUMBER ...]");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sum_numbers;

    fn inputs(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

    #[test]
    fn sums_numbers_and_accepts_boundaries() {
        assert_eq!(sum_numbers(&inputs(&["10", "20", "30"])), Ok(60));
        assert_eq!(sum_numbers(&inputs(&["10", "20", "5"])), Ok(35));
        assert_eq!(sum_numbers(&inputs(&["0"])), Ok(0));
        assert_eq!(sum_numbers(&inputs(&["4294967295", "0"])), Ok(u32::MAX));
    }

    #[test]
    fn rejects_missing_or_invalid_numbers() {
        assert!(sum_numbers(&[]).is_err());
        for invalid in ["hello", "-1", "1.5", "4294967296", ""] {
            assert!(sum_numbers(&inputs(&["10", invalid])).is_err());
        }
    }

    #[test]
    fn rejects_an_overflowing_total() {
        assert_eq!(
            sum_numbers(&inputs(&["4294967295", "1"])),
            Err("total exceeds 4294967295".to_owned())
        );
    }
}
