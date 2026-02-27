use std::{borrow::Cow, iter::Peekable};

use crate::{
    Flags,
    folder::{FMsg, Foldable, Folder, Token},
};

pub struct StrProgram<I> {
    folder: I,
    indentation: String,
}

// folder::Folder<'a, StringifyBlocks<'a>, FMsg<'a, StringifyBlocks<'a>>>;

impl<'a, F: Foldable<'a>> StrProgram<Peekable<Folder<'a, F, FMsg<'a, F>>>> {
    pub(crate) fn from_folder(folder: Folder<'a, F, FMsg<'a, F>>) -> Self {
        Self {
            folder: folder.peekable(),
            indentation: String::new(),
        }
    }
    pub fn new(strat: &'a F, init: F::Compound) -> Self {
        Self::from_folder(Folder::<'a, F, FMsg<'a, F>>::new(strat, init))
    }
}
impl<'a, F: Foldable<'a, Flags = Flags, Literal = Cow<'a, str>>> Iterator
    for StrProgram<Peekable<Folder<'a, F, FMsg<'a, F>>>>
where
    F::Error: PartialEq,
{
    type Item = Result<Cow<'a, str>, F::Error>;
    fn next(&mut self) -> Option<Self::Item> {
        while let Some(token) = self.folder.next() {
            let token = match token {
                Ok(token) => token,
                Err(token) => return Some(Err(token)),
            };

            match token {
                Token::Lit(l) => return Some(Ok(l)),
                Token::Flag(Flags::StmtFinished)
                    if self.folder.peek() != Some(&Ok(Token::Flag(Flags::CloseBlock))) =>
                {
                    return Some(Ok(Cow::Owned(format!("\n{}", self.indentation))));
                }

                Token::Flag(Flags::CloseBlock) if self.indentation.len() >= 4 => {
                    self.indentation.pop();
                    self.indentation.pop();
                    self.indentation.pop();
                    self.indentation.pop();
                    return Some(Ok(Cow::Owned(format!("\n{}}}", self.indentation))));
                }
                Token::Flag(Flags::CloseBlock) => self.indentation.clear(),
                Token::Flag(Flags::OpenBlock) => {
                    self.indentation.push_str("    ");
                    return Some(Ok(Cow::Owned(format!(" {{\n{}", self.indentation))));
                }
                Token::Flag(Flags::EmptyOption) | Token::Flag(Flags::StmtFinished) => {
                    continue;
                }
            }
        }
        None
    }
}
