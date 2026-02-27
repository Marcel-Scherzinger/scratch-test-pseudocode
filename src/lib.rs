mod expanding;
pub mod folder;
mod str_program;
mod stringify_attrs;
use std::borrow::Cow;

use itertools::Itertools;
use smodel::{Id, ProjectDoc, blocks::*, error::BlockReferenceInvalid};

use crate::folder::{FMsg, Foldable, Message};
pub use str_program::StrProgram;

pub fn stringify_all_entry_points<
    'a,
    F: Foldable<'a, Flags = Flags, Literal = Cow<'a, str>, Compound = &'a smodel::Id>,
>(
    strategy: &'a F,
    doc: &'a smodel::ProjectDoc,
) -> impl Iterator<Item = Result<String, F::Error>>
where
    F::Error: PartialEq,
{
    let starts = doc
        .ids_with_opcodes()
        .flat_map(|(id, opcode)| {
            matches!(
                opcode,
                BlockKindUnit::Event(_) | BlockKindUnit::ProceduresDefinition
            )
            .then_some((opcode, id))
        })
        .sorted()
        .map(|(_, id)| id);

    starts.map(|init| StrProgram::new(strategy, init).collect::<Result<String, _>>())
}

pub type StringifyFolder<'a> =
    folder::Folder<'a, StringifyBlocks<'a>, FMsg<'a, StringifyBlocks<'a>>>;

pub struct StringifyBlocks<'a> {
    doc: &'a ProjectDoc,
}
impl<'a> StringifyBlocks<'a> {
    pub fn new(doc: &'a ProjectDoc) -> Self {
        Self { doc }
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Flags {
    OpenBlock,
    CloseBlock,
    StmtFinished,
    EmptyOption,
}
impl<'a> folder::MakeMsg<'a, StringifyBlocks<'a>> for &'a Flags {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        folder::flag(*self)
    }
}
impl<'a> folder::MakeMsg<'a, StringifyBlocks<'a>> for Flags {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        folder::flag(self)
    }
}
impl<'a, F: Foldable<'a>> folder::MakeMsg<'a, F> for Message<F::Compound, F::Literal, F::Flags> {
    fn make_msg(self) -> FMsg<'a, F> {
        self
    }
}
fn next_to_msg<L, F>(id: Option<&smodel::Id>) -> Message<&smodel::Id, L, F> {
    if let Some(id) = id {
        Message::Comp(id)
    } else {
        Message::Multiple(vec![])
    }
}

#[derive(Debug, PartialEq, Clone, thiserror::Error)]
pub enum StringifyBlocksError {
    #[error("block-reference: {0}")]
    Reference(#[from] smodel::error::BlockReferenceInvalid),
    #[error("format error: {0}")]
    Format(&'static str),
}

impl<'a> folder::Foldable<'a> for StringifyBlocks<'a> {
    type Flags = Flags;
    type Literal = Cow<'a, str>;
    type Compound = &'a Id;
    type Error = StringifyBlocksError;

    fn call(
        &self,
        data: Self::Compound,
    ) -> Result<Vec<folder::Message<Self::Compound, Self::Literal, Self::Flags>>, Self::Error> {
        let block = self
            .doc
            .get_block(data)
            .map_err(|_| BlockReferenceInvalid::IdNotFound)?;
        self.expand(block.inner(), block.next().as_ref())
    }
}
