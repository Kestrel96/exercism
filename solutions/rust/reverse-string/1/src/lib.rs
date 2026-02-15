use unicode_segmentation::UnicodeSegmentation;

pub fn reverse(input: &str) -> String {
    let mut reversed = String::with_capacity(input.len());

    for g in input.graphemes(true).rev() {
        reversed.push_str(g);
    }

    reversed
}
