use crate::folder::Message;

pub trait Foldable<'a> {
    type Compound;
    type Literal;
    type Flags;
    type Error;

    fn call(&self, data: Self::Compound) -> Result<Vec<FMsg<'a, Self>>, Self::Error>;
}
pub type FMsg<'a, F> = Message<
    <F as Foldable<'a>>::Compound,
    <F as Foldable<'a>>::Literal,
    <F as Foldable<'a>>::Flags,
>;
