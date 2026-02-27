use std::ops::Deref;

use crate::{
    Flags, StringifyBlocks,
    folder::{FMsg, MakeMsg, Message, b_lit, comp, flag, o_lit},
};
use smodel::attrs::{
    ArgumentReporterName, BroadcastId, Color, DropdownMenuOf, Expression, List, RefBlock, Variable,
    dropdowns::{
        ChooseClone, DirectDropdownOf, ForwardBackward, GreaterThan, LooksBackdropnumbername,
        LooksBackdrops, LooksCostume, LooksEffect, LooksGotoFrontBack, MotionPointtowards,
        MotionRotationstyle, PenColorParam, PossibleGlideToPos, PossibleGoToPos, SensingDistanceto,
        SensingDragmode, SensingKeyoptions, SensingOfObject, SensingOfProperty,
        SensingTouchingobject, SoundEffect, SoundSounds, Text2SpeechLanguages, Text2SpeechVoices,
    },
};
use smodel::blocks::ProcedureId;
use svalue::SValue;

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a str {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(self)
    }
}
impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a DirectDropdownOf<svalue::ARc<str>> {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(self)
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a BroadcastId {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(self.human_name())
    }
}

impl<'a, T> MakeMsg<'a, StringifyBlocks<'a>> for &'a RefBlock<T> {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        comp(self.id())
    }
}

impl<'a, L, R> MakeMsg<'a, StringifyBlocks<'a>> for &'a either::Either<L, R>
where
    &'a L: MakeMsg<'a, StringifyBlocks<'a>>,
    &'a R: MakeMsg<'a, StringifyBlocks<'a>>,
{
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        match self {
            either::Either::Left(l) => l.make_msg(),
            either::Either::Right(r) => r.make_msg(),
        }
    }
}
impl<'a, T> MakeMsg<'a, StringifyBlocks<'a>> for &'a Option<RefBlock<T>> {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        if let Some(v) = self {
            comp(v.id())
        } else {
            flag(Flags::EmptyOption)
        }
    }
}

impl<'a, T> MakeMsg<'a, StringifyBlocks<'a>> for &'a DirectDropdownOf<T>
where
    &'a T: MakeMsg<'a, StringifyBlocks<'a>>,
{
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a, T> MakeMsg<'a, StringifyBlocks<'a>> for &'a DropdownMenuOf<T>
where
    &'a T: MakeMsg<'a, StringifyBlocks<'a>>,
{
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a GreaterThan {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        match self {
            GreaterThan::Timer => b_lit("timer"),
            GreaterThan::Loudness => b_lit("loudness"),
        }
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a ChooseClone {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(self.deref())
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a LooksEffect {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            LooksEffect::Color => "color",
            LooksEffect::Whirl => "whirl",
            LooksEffect::Ghost => "ghost",
            LooksEffect::Mosaic => "mosaic",
            LooksEffect::Fisheye => "fisheye",
            LooksEffect::Pixelate => "pixelate",
            LooksEffect::Brightness => "brightness",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a LooksGotoFrontBack {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            LooksGotoFrontBack::Back => "back",
            LooksGotoFrontBack::Front => "front",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a LooksCostume {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}
impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingKeyoptions {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingTouchingobject {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            SensingTouchingobject::Edge => "edge",
            SensingTouchingobject::Mouse => "mouse",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a LooksBackdrops {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        match self {
            LooksBackdrops::Next => b_lit("next"),
            LooksBackdrops::Previous => b_lit("previous"),
            LooksBackdrops::ByName(val) => val.make_msg(),
        }
    }
}
impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a ForwardBackward {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            ForwardBackward::Forward => "forward",
            ForwardBackward::Backward => "backward",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a List {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.name().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a Variable {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.name().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingOfProperty {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            SensingOfProperty::Timer => "timer",
            SensingOfProperty::Volume => "volume",
            SensingOfProperty::Other(s) => s,
        })
    }
}
impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingDistanceto {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            SensingDistanceto::Mouse => "mouse",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a PossibleGoToPos {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            PossibleGoToPos::Mouse => "mouse",
            PossibleGoToPos::Random => "random",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a PossibleGlideToPos {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            PossibleGlideToPos::Mouse => "mouse",
            PossibleGlideToPos::Random => "random",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a MotionPointtowards {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            MotionPointtowards::Mouse => "mouse",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a MotionRotationstyle {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            MotionRotationstyle::LeftRight => "left-right",
            MotionRotationstyle::DontRotate => "dont-rotate",
            MotionRotationstyle::AllAround => "all-around",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingDragmode {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            SensingDragmode::Draggable => "draggable",
            SensingDragmode::NotDraggable => "not draggable",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SoundEffect {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            SoundEffect::Pitch => "pitch",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SoundSounds {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a Color {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.hex().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a Text2SpeechVoices {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a Text2SpeechLanguages {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a ArgumentReporterName {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.deref().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a ProcedureId {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        self.proccode().make_msg()
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a PenColorParam {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            PenColorParam::Color => "color",
            PenColorParam::Brightness => "brightness",
            PenColorParam::Saturation => "saturation",
            PenColorParam::Transparency => "transparency",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a LooksBackdropnumbername {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(match self {
            LooksBackdropnumbername::Name => "name",
            LooksBackdropnumbername::Number => "number",
        })
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a SensingOfObject {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        b_lit(self.deref())
    }
}

impl<'a> MakeMsg<'a, StringifyBlocks<'a>> for &'a Expression {
    fn make_msg(self) -> FMsg<'a, StringifyBlocks<'a>> {
        match self {
            Expression::Lit(value) => match value {
                SValue::Int(i) => o_lit(i.to_string()),
                SValue::Float(f) => o_lit(f.to_string()),
                SValue::Bool(true) => b_lit("true"),
                SValue::Bool(false) => b_lit("false"),
                SValue::Text(t) if value.is_number() => b_lit(t),
                SValue::Text(t) => Message::Multiple(vec![b_lit("'"), b_lit(t), b_lit("'")]),
            },
            Expression::Var(var) => {
                Message::Multiple(vec![b_lit("(read-var "), b_lit(var.name()), b_lit(")")])
            }
            Expression::Lis(lis) => b_lit(lis.name()),
            Expression::Blo(block) => {
                Message::Multiple(vec![b_lit("("), comp(block.id()), b_lit(")")])
            }
        }
    }
}
