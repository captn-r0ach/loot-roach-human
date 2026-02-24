use crate::common::Smell;
use std::collections::HashMap;

// === Entropy sniffer ===
pub fn sniff_entropy(content: &str) -> Vec<Smell> {
    // TODO: add the high entropy line(s) to message for quick operator glancing

    let tokenized_words = content.split_whitespace();

    let high_entropy_count = tokenized_words
        .filter(|word| word.len() >= 16)
        .map(compute_shannon_entropy)
        .filter(|entropy| entropy > &4.5)
        .count();

    if high_entropy_count < 1 {
        return vec![];
    }
    vec![Smell::new("entropy_sniffer", 10, "")]
}

fn compute_shannon_entropy(astring: &str) -> f64 {
    let mut char_freq_map = HashMap::new();

    // compute frequency
    for c in astring.chars() {
        *char_freq_map.entry(c).or_insert(0) += 1;
    }

    // compute probability and entropy
    let mut entropy = 0.0;
    let string_len = astring.len() as f64;
    for freq in char_freq_map.values() {
        let p = *freq as f64 / string_len;
        entropy += -p * p.log2();
    }

    entropy
}
