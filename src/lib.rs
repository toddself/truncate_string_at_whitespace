fn find_char_bytes_len(ch: &char) -> i32 {
    let mut b = [0; 4];
    ch.encode_utf8(&mut b);
    let mut clen = 0;
    for a in b.iter() {
        clen += match a {
            0 => 0,
            _ => 1,
        }
    }
    clen
}

pub fn truncate_text(text: &str, tlen: usize) -> &str {
    if text.len() <= tlen {
        return text;
    }

    let mut char_indices = text.char_indices();
    let mut split_index = 0;
    let mut count = 0;

    while let Some((i, ch)) = char_indices.next() {
        if count == tlen {
            split_index = i;
            break;
        }
        count += 1;
    }

    if count < tlen {
        return text;
    }

    let slice = &text[..split_index];
    if slice.ends_with(char::is_whitespace) {
        return slice.trim_end();
    }

    let mut back = slice;
    while !back.is_empty() {
        if back.ends_with(char::is_whitespace) {
            return back.trim_end();
        }
        back = &back[..back.char_indices().rev().nth(1).map_or(0, |(i, _)| i)];
    }

    let mut fwd_index = split_index;
    for (i, ch) in text[split_index..].char_indices() {
        if ch.is_whitespace() {
            fwd_index += i;
            break;
        }
    }

    &text[fwd_index..]
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_on_short_string() {
        assert_eq!(truncate_text("test", 7), "test");
    }

    #[test]
    fn truncates_on_whitespace_exact() {
        assert_eq!(truncate_text("test test", 4), "test");
    }

    #[test]
    fn truncates_on_whitespace_after() {
        assert_eq!(truncate_text("test test", 3), "test");
    }

    #[test]
    fn truncates_on_whitespace_before() {
        assert_eq!(truncate_text("test test", 5), "test");
    }

    #[test]
    fn truncates_on_whitespace_unicode() {
        assert_eq!(truncate_text("te😀t test", 5), "te😀t");
    }

    #[test]
    fn truncates_on_whitespace_unicode2() {
        assert_eq!(truncate_text("te😀t test", 3), "test");
    }
}
