use crate::folder::{FMsg, Foldable, Message, Token};

pub struct Folder<'a, F, M> {
    foldable: &'a F,
    stack: Vec<M>,
}

impl<'a, F: Foldable<'a>> Folder<'a, F, FMsg<'a, F>> {
    pub fn new(foldable: &'a F, start: F::Compound) -> Self {
        Self {
            foldable,
            stack: vec![Message::Comp(start)],
        }
    }
    fn push_expanded_compound(&mut self, c: F::Compound) -> Result<(), F::Error> {
        self.stack.extend(self.foldable.call(c)?.into_iter().rev());
        Ok(())
    }
}

impl<'a, F: Foldable<'a>> Iterator for Folder<'a, F, FMsg<'a, F>> {
    type Item = Result<Token<F::Literal, F::Flags>, F::Error>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some(top) = self.stack.pop() {
            match top {
                Message::Comp(c) => {
                    if let Err(err) = self.push_expanded_compound(c) {
                        return Some(Err(err));
                    }
                }
                Message::Token(t) => return Some(Ok(t)),
                Message::Multiple(v) => {
                    self.stack.extend(v.into_iter().rev());
                }
            }
        }
        None
    }
}
