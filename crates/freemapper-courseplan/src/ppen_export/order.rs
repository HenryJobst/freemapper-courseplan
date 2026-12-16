// SPDX-License-Identifier: AGPL-3.0-or-later

//! The order of the `special-object` elements in a patched `.ppen` (ADR 0130).
//!
//! The patch writer of the core keeps the elements of the base file where they are, so a changed layer order
//! of the project would not reach the file. The elements are moved here, after the patch, into the slots the
//! special objects of the project hold, in the order of the project's list.

/// Moves the `special-object` elements of `text` so that those named in `order` (Purple Pen ids, back to
/// front) follow that order. The elements keep the places in the file that special objects of `order` held,
/// elements not in `order` stay where they are, and no other line changes. A text without such elements, or
/// whose elements are not on lines of their own, is returned as it is.
pub(super) fn special_objects(text: &str, order: &[u32]) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    // (first line, last line, id) per element.
    let mut blocks: Vec<(usize, usize, u32)> = Vec::new();
    let mut open: Option<(usize, u32)> = None;
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if open.is_none()
            && let Some(rest) = t.strip_prefix("<special-object ")
        {
            let Some(id) = rest
                .split("id=\"")
                .nth(1)
                .and_then(|r| r.split('"').next())
                .and_then(|r| r.parse().ok())
            else {
                return text.to_owned();
            };
            // An element on one line (self-closing or closed at the end), or the first line of a longer one.
            if t.trim_end().ends_with("/>") || t.contains("</special-object>") {
                blocks.push((i, i, id));
            } else {
                open = Some((i, id));
            }
        } else if let Some((first, id)) = open
            && t.starts_with("</special-object>")
        {
            blocks.push((first, i, id));
            open = None;
        }
    }
    if open.is_some() {
        return text.to_owned();
    }
    let wanted: Vec<&(usize, usize, u32)> = order
        .iter()
        .filter_map(|id| blocks.iter().find(|b| b.2 == *id))
        .collect();
    let slots: Vec<&(usize, usize, u32)> = blocks.iter().filter(|b| order.contains(&b.2)).collect();
    if wanted.len() != slots.len() || wanted.iter().zip(&slots).all(|(a, b)| a.2 == b.2) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < lines.len() {
        if let Some(k) = slots.iter().position(|s| s.0 == i) {
            let (first, last, _) = *wanted[k];
            for line in &lines[first..=last] {
                out.push_str(line);
            }
            i = slots[k].1 + 1;
        } else {
            out.push_str(lines[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::special_objects;

    const FILE: &str = "<e>\n  <control id=\"1\"/>\n  <special-object id=\"10\" kind=\"a\">\n    <x/>\n  </special-object>\n  <leg/>\n  <special-object id=\"11\" kind=\"b\"/>\n  <special-object id=\"12\" kind=\"c\">\n    <y/>\n  </special-object>\n</e>\n";

    #[test]
    fn same_order_changes_nothing() {
        assert_eq!(special_objects(FILE, &[10, 11, 12]), FILE);
    }

    #[test]
    fn elements_swap_into_each_others_slots() {
        let out = special_objects(FILE, &[12, 11, 10]);
        let ids: Vec<&str> = out
            .lines()
            .filter(|l| l.contains("<special-object"))
            .collect();
        assert!(ids[0].contains("id=\"12\"") && ids[2].contains("id=\"10\""));
        assert!(out.contains("<leg/>\n  <special-object id=\"11\""));
        assert_eq!(out.lines().count(), FILE.lines().count());
    }

    #[test]
    fn unlisted_elements_and_unknown_ids_stay() {
        let out = special_objects(FILE, &[99, 12, 10]);
        assert!(out.contains("id=\"11\""));
        let first = out.find("id=\"12\"").unwrap();
        let last = out.rfind("id=\"10\"").unwrap();
        assert!(first < last);
    }

    #[test]
    fn a_text_without_elements_is_returned_as_it_is() {
        assert_eq!(special_objects("<e/>\n", &[1, 2]), "<e/>\n");
    }
}
