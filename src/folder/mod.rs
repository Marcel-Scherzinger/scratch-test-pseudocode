mod driver;
mod foldable;
mod messages;

pub use driver::Folder;
pub use foldable::FMsg;
pub use foldable::Foldable;
pub use messages::Message;
pub use messages::Token;

pub trait MakeMsg<'a, F: Foldable<'a>> {
    fn make_msg(self) -> FMsg<'a, F>;
}

macro_rules! mvec {
    ($($item: expr),*) => {
        vec![$($crate::folder::MakeMsg::make_msg($item)),*]
    };
}
pub(crate) use mvec;

pub fn lit<C, L, F>(l: L) -> Message<C, L, F> {
    Message::Token(Token::Lit(l))
}
pub fn b_lit<'a, C, L: ToOwned + ?Sized, F>(l: &'a L) -> Message<C, std::borrow::Cow<'a, L>, F> {
    Message::Token(Token::Lit(std::borrow::Cow::Borrowed(l)))
}
pub fn o_lit<'a, C, L: ToOwned + ?Sized, F>(l: L::Owned) -> Message<C, std::borrow::Cow<'a, L>, F> {
    Message::Token(Token::Lit(std::borrow::Cow::Owned(l)))
}

pub fn flag<C, S, F>(f: F) -> Message<C, S, F> {
    Message::Token(Token::Flag(f))
}

pub fn comp<C, S, F>(c: C) -> Message<C, S, F> {
    Message::Comp(c)
}
