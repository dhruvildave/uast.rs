//! Utility function for splitting line and converting

pub(crate) fn split_line_and_convert<F>(f: F, s: &str) -> String
where
    F: Fn(&str, &mut String),
{
    let mut res = String::with_capacity(s.len());

    // Insert one ASCII space between input words, even if a word maps to nothing.
    for (i, word) in s.split_whitespace().enumerate() {
        if i > 0 {
            res.push(' ');
        }
        f(word, &mut res);
    }
    res
}

/// First code point of the ASCII block. ASCII characters index the table directly.
pub(crate) const ASCII_START: usize = 0x0000;

/// First code point of the Devanāgarī block, shared by both conversion tables.
pub(crate) const DEVANĀGARĪ_START: usize = 0x0900;

/// Number of code points in each input block, ASCII (U+0000–U+007F)
/// and Devanāgarī (U+0900–U+097F).
pub(crate) const BLOCK_SIZE: usize = 0x80;

/// Expand a sparse mapping for one input block at compile time.
/// Missing entries stay unmapped, including gaps inside the block.
pub(crate) const fn lookup_table<T: Copy>(
    entries: &[(char, T)],
    start: usize,
) -> [Option<T>; BLOCK_SIZE] {
    let mut table = [None; BLOCK_SIZE];
    // Walk the zero-based source slice one entry at a time during const evaluation.
    let mut i = 0;
    while i < entries.len() {
        let (key, value) = entries[i];
        let index = key as usize - start;
        assert!(table[index].is_none());
        table[index] = Some(value);
        i += 1;
    }
    table
}

/// Whether `items` are strictly increasing: sorted, with no duplicates.
#[cfg(test)]
pub(crate) fn strictly_increasing<K: PartialOrd>(items: impl IntoIterator<Item = K>) -> bool {
    items.into_iter().is_sorted_by(|a, b| a < b)
}

/// Whether the keys of a `(key, value)` lookup table are strictly increasing.
#[cfg(test)]
pub(crate) fn keys_strictly_increasing<K: PartialOrd, V>(table: &[(K, V)]) -> bool {
    strictly_increasing(table.iter().map(|(k, _)| k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_table_preserves_block_edges_and_leaves_gaps_unmapped() {
        // Exercise the first and last slots of a nonzero block, in reverse order.
        let entries = [('\u{097f}', "last"), ('\u{0900}', "first")];
        let table = lookup_table(&entries, DEVANĀGARĪ_START);

        assert_eq!(table[0], Some("first"));
        assert_eq!(table[BLOCK_SIZE - 1], Some("last"));
        assert!(table[1..BLOCK_SIZE - 1].iter().all(Option::is_none));
    }

    #[test]
    #[should_panic(expected = "table[index].is_none()")]
    fn lookup_table_rejects_duplicate_keys() {
        lookup_table(&[('k', "k"), ('k', "kh")], ASCII_START);
    }

    #[test]
    fn strictly_increasing_rejects_unsorted_and_duplicate_keys() {
        assert!(strictly_increasing([1, 2, 3]));
        assert!(strictly_increasing(Vec::<i32>::new()));
        assert!(!strictly_increasing([1, 3, 2]));
        assert!(!strictly_increasing([1, 1]));
        assert!(keys_strictly_increasing(&[('a', 0), ('b', 0)]));
        assert!(!keys_strictly_increasing(&[('a', 0), ('a', 1)]));
    }
}
