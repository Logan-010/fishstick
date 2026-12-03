#[derive(Debug, PartialEq)]
pub(super) enum Command<'a> {
    Exit,
    New,
    Load(&'a str),
    Message(&'a str),
    Invalid,
}

pub(super) fn command(input: &str) -> Command<'_> {
    let input = input.trim();
    let parts: Vec<_> = input.split_whitespace().collect();
    match parts.as_slice() {
        ["/exit"] => Command::Exit,
        ["/new"] => Command::New,
        ["/load", id] => Command::Load(id),
        _ if input.starts_with('/') => Command::Invalid,
        _ => Command::Message(input),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands() {
        assert_eq!(command(" /exit "), Command::Exit);
        assert_eq!(command("/new"), Command::New);
        assert_eq!(command("/load abc"), Command::Load("abc"));
        assert_eq!(command("/load"), Command::Invalid);
        assert_eq!(command("/load abc def"), Command::Invalid);
        assert_eq!(command("/exit now"), Command::Invalid);
        assert_eq!(command("hello"), Command::Message("hello"));
    }
}
