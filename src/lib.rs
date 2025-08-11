use std::iter::Enumerate;


#[derive(Debug, PartialEq, Clone, Copy)]
pub struct LedCycle {
    on_time: u32,
    off_time: u32,
}

pub const fn char_to_cycles(c: char) -> Enumerate<LedCycle> {
    match c {
        'A' => vec![LedCycle { on_time: 1, off_time: 1 }, LedCycle { on_time: 3, off_time: 3 }],
        _ => vec![LedCycle { on_time: 1, off_time: 1 }, LedCycle { on_time: 3, off_time: 3 }],
    }.into_iter().enumerate()
}

pub const fn transcribe(input: &str) -> Vec<LedCycle> {
    return input.chars().into_iter()
            .flat_map(char_to_cycles)
            .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_to_cycles_a_returns_two_cycles() {
        let result = char_to_cycles('A');
        
        assert_eq!(result.count(), 2);
    }

    #[test]
    fn a_returns_two_cycles() {
        let result = transcribe("A");
        
        assert_eq!(result.count(), 2);
    }
}
