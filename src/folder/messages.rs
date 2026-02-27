#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Token<Literal, Flags> {
    Lit(Literal),
    Flag(Flags),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Message<Compound, Literal, Flags> {
    Comp(Compound),
    Token(Token<Literal, Flags>),
    Multiple(Vec<Self>),
}
