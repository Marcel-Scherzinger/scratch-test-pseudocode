use std::ops::Deref;

use smodel::{
    Id,
    attrs::dropdowns::{OperatorMathop, SensingCurrent},
    blocks::*,
};

use crate::{
    Flags, StringifyBlocks, StringifyBlocksError,
    folder::{self, FMsg, MakeMsg, comp, flag, mvec},
    next_to_msg,
};

impl<'a> StringifyBlocks<'a> {
    pub(crate) fn expand(
        &self,
        data: &'a BlockKind,
        next: Option<&'a Id>,
    ) -> Result<Vec<FMsg<'a, Self>>, <Self as folder::Foldable<'a>>::Error> {
        let mut expanded = match data {
            BlockKind::Stmt(stmt) => {
                let mut ex = self.expand_stmt(stmt)?;
                ex.push(flag(Flags::StmtFinished));
                ex
            }
            BlockKind::Event(event) => {
                let mut ex = self.expand_event(event);
                ex.extend(vec![
                    Flags::OpenBlock.make_msg(),
                    next_to_msg(next),
                    Flags::CloseBlock.make_msg(),
                ]);
                return Ok(ex);
            }
            BlockKind::ExprCmp(ExprOrCmpBlockKind::Cmp(cmp)) => self.expand_cmp(cmp),
            BlockKind::ExprCmp(ExprOrCmpBlockKind::Expr(expr)) => self.expand_expr(expr),
            BlockKind::ProceduresDefinition(ProceduresDefinition::ProceduresDefinition {
                prototype,
            }) => {
                let prototype = self.doc.get_specific_kind(prototype)?;
                let proccode = prototype.proccode();
                let arguments = prototype.arguments();

                let mut out = mvec!("define-procedure '", proccode.as_ref(), "'");

                if !arguments.is_empty() {
                    for arg in arguments.iter() {
                        out.extend(mvec!(" ", arg.name().as_str()));
                    }
                };
                out.extend(vec![
                    Flags::OpenBlock.make_msg(),
                    next_to_msg(next),
                    Flags::CloseBlock.make_msg(),
                ]);
                return Ok(out);
            }
            BlockKind::ProceduresPrototype(_def) => vec![],
        };
        if let Some(next) = next {
            expanded.push(comp(next));
        }
        Ok(expanded)
    }

    fn expand_expr(&self, data: &'a ExprBlockKind) -> Vec<FMsg<'a, Self>> {
        use ExprBlockKind as E;
        match data {
            E::SensingAnswer => mvec!("read last-answer"),
            E::OperatorMultiply { num1, num2 } => mvec!(num1, " * ", num2),
            E::OperatorJoin { string1, string2 } => mvec!("concat ", string1, " with ", string2),
            E::SensingLoudness => mvec!("read loudness"),
            E::LooksSize => mvec!("read sprite-size"),
            E::SoundVolume => mvec!("read volume"),
            E::SensingTimer => mvec!("read timer"),
            E::SensingMousex => mvec!("read mouse-x-position"),
            E::SensingMousey => mvec!("read mouse-y-position"),
            E::MotionDirection => mvec!("read sprite-direction"),
            E::MotionXposition => mvec!("read sprite-x-position"),
            E::MotionYposition => mvec!("read sprite-y-position"),
            E::ArgumentReporterStringNumber { value } => mvec!("read-parameter ", value),
            E::DataItemnumoflist { list, item } => {
                mvec!("first-index-of-item-in-list ", item, " ", list)
            }
            E::DataItemoflist { list, index } => mvec!("list-item-at-index ", list, " ", index),
            E::DataLengthoflist { list } => mvec!("number-of-items-in-list ", list),
            E::LooksBackdropnumbername { number_name } => {
                mvec!("read-backdrop-property ", number_name)
            }
            E::LooksCostumenumbername { number_name } => {
                mvec!("read-costume-property ", number_name)
            }
            E::MotionIfonedgebounce => mvec!("read if-on-edge-bounce"),
            E::OperatorAdd { num1, num2 } => mvec!(num1, " + ", num2),
            E::OperatorMod { num1, num2 } => mvec!(num1, " mod ", num2),
            E::OperatorSubtract { num1, num2 } => mvec!(num1, " - ", num2),
            E::OperatorDivide { num1, num2 } => mvec!(num1, " / ", num2),
            E::OperatorMathop { operator, num } => match operator.deref().deref() {
                OperatorMathop::Ln => mvec!("ln ", num),
                OperatorMathop::Cos => mvec!("cos ", num),
                OperatorMathop::Sin => mvec!("sin ", num),
                OperatorMathop::Tan => mvec!("tan ", num),
                OperatorMathop::Exp => mvec!("exp ", num),
                OperatorMathop::Abs => mvec!("abs ", num),
                OperatorMathop::Log => mvec!("log ", num),
                OperatorMathop::Sqrt => mvec!("sqrt ", num),
                OperatorMathop::Floor => mvec!("floor ", num),
                OperatorMathop::Ceiling => mvec!("ceil ", num),
                OperatorMathop::ArcusTan => mvec!("arctan", num),
                OperatorMathop::ArcusSin => mvec!("arcsin", num),
                OperatorMathop::ArcusCos => mvec!("arccos", num),
                OperatorMathop::TenRaisedTo => mvec!("10 ^ ", num),
            },
            E::OperatorRound { num } => mvec!("round ", num),
            E::OperatorRandom { from, to } => mvec!("random-from-to ", from, " ", to),
            E::OperatorLength { string } => mvec!("length-of-text ", string),
            E::OperatorLetterOf { letter, string } => {
                mvec!("n-th-letter-of-string ", letter, " ", string)
            }
            E::SensingDayssince2000 => mvec!("read days-since-2000"),
            E::SensingDistanceto { distancetomenu } => mvec!("distance-to ", distancetomenu),
            E::SensingCurrent { currentmenu } => {
                mvec![match currentmenu.deref().deref() {
                    SensingCurrent::Year => "read year",
                    SensingCurrent::Date => "read date",
                    SensingCurrent::Hour => "read hour",
                    SensingCurrent::Minute => "read minute",
                    SensingCurrent::Second => "read second",
                    SensingCurrent::Month => "read month",
                    SensingCurrent::DayOfWeek => "read day-of-week",
                }]
            }
            E::SensingOf { property, object } => mvec!("sensing-prop-of ", property, " ", object),
            E::SensingUsername => mvec!("read username"),
        }
    }
    fn expand_cmp(&self, data: &'a CmpBlockKind) -> Vec<FMsg<'a, Self>> {
        use CmpBlockKind as C;
        match data {
            C::OperatorOr { operand1, operand2 } => mvec!(operand1, " || ", operand2),
            C::OperatorAnd { operand1, operand2 } => mvec!(operand1, " && ", operand2),
            C::OperatorLt { operand1, operand2 } => mvec!(operand1, " < ", operand2),
            C::OperatorGt { operand1, operand2 } => mvec!(operand1, " > ", operand2),
            C::OperatorNot { operand } => mvec!("!", operand),
            C::OperatorEquals { operand1, operand2 } => mvec!(operand1, " == ", operand2),
            C::OperatorContains { string1, string2 } => {
                mvec!("does ", string1, " contain ", string2)
            }
            C::SensingMousedown => mvec!("sensing is-mousedown"),
            C::SensingTouchingcolor { color } => mvec!("touching-color ", color),
            C::SensingTouchingobject { object } => mvec!("touching-object ", object),
            C::SensingColoristouchingcolor { color, color2 } => {
                mvec!("color-touching ", color, " ", color2)
            }
            C::ArgumentReporterBoolean { value } => mvec!("read-bool-parameter", value),
            C::DataListcontainsitem { list, item } => mvec!("does ", list, " contain item ", item),
            C::SensingKeyoptions { key_option } => mvec!("key-options ", key_option),
            C::SensingKeypressed { key_option } => mvec!("is-key-pressed ", key_option),
        }
    }

    fn expand_stmt(
        &self,
        data: &'a StmtBlockKind,
    ) -> Result<Vec<FMsg<'a, Self>>, <Self as folder::Foldable<'a>>::Error> {
        use StmtBlockKind as S;
        Ok(match data {
            S::PenUp => mvec!("pen up"),
            S::PenDown => mvec!("pen down"),
            S::PenClear => mvec!("pen clear"),
            S::PenStamp => mvec!("pen stamp"),
            S::PenSetPenSizeTo { size } => mvec!("pen set pen size to (", size, ")"),
            S::PenSetPenColorToColor { color } => mvec!("pen set pen color to (", color, ")"),
            S::PenSetPenColorParamTo { color_param, value } => mvec!(
                "pen set pen color param '",
                color_param,
                "' to (",
                value,
                ")"
            ),
            S::PenChangePenSizeBy { size } => mvec!("pen change pen size by (", size, ")"),
            S::PenChangePenColorParamBy { color_param, value } => mvec!(
                "pen change pen color param '",
                color_param,
                "' by (",
                value,
                ")"
            ),

            S::Text2SpeechSetVoice { voice } => mvec!("set text2speech voice to (", voice, ")"),
            S::Text2SpeechSetLanguage { language } => {
                mvec!("set text2speech language to (", language, ")")
            }
            S::Text2SpeechSpeakAndWait { words } => mvec!("text2speech say (", words, ")"),

            S::ProceduresCall {
                procedure_id,
                arguments,
                warp: _,
            } => {
                let proc = self
                    .doc
                    .targets()
                    .iter()
                    .flat_map(|t| t.procedures().get(procedure_id))
                    .next()
                    .ok_or(StringifyBlocksError::Format("no procedure for call found"))?;
                let proccode = proc.proccode();

                let mut o = mvec!("call procedure '", proccode.as_ref(), "'");
                if !arguments.is_empty() {
                    o.push(" with ".make_msg());
                    for (arg_id, val) in arguments.iter() {
                        let name = proc
                            .arguments()
                            .iter()
                            .find(|a| a.argument_id() == arg_id)
                            .map(|x| x.name().as_str())
                            .ok_or(StringifyBlocksError::Format(
                                "no name for procedure argument found",
                            ))?;
                        if let Some(val) = val {
                            o.extend(mvec!(name, " = ", val));
                        } else {
                            o.extend(mvec!(name, " = ", "null"));
                        }
                    }
                }
                o
            }

            S::ControlIf {
                condition,
                substack,
            } => mvec!(
                "if (",
                condition,
                ")",
                Flags::OpenBlock,
                substack,
                Flags::CloseBlock
            ),
            S::ControlIfElse {
                condition,
                substack,
                substack2,
            } => mvec!(
                "if (",
                condition,
                ")",
                Flags::OpenBlock,
                substack,
                Flags::CloseBlock,
                " else",
                Flags::OpenBlock,
                substack2,
                Flags::CloseBlock
            ),
            S::ControlStop { stop_option } => mvec!("stop ", stop_option),
            S::ControlWait { duration } => mvec!("wait (", duration, ") seconds"),
            S::ControlRepeat { times, substack } => mvec!(
                "repeat (",
                times,
                ") times",
                Flags::OpenBlock,
                substack,
                Flags::CloseBlock
            ),
            S::ControlStartAsClone => mvec!("start as clone"),
            S::ControlDeleteThisClone => mvec!("delete this clone"),
            S::ControlForever { substack } => mvec!(
                "loop forever",
                Flags::OpenBlock,
                substack,
                Flags::CloseBlock
            ),
            S::ControlWaitUntil { condition } => mvec!("wait until (", condition, ") is true"),
            S::ControlRepeatUntil {
                condition,
                substack,
            } => mvec!(
                "repeat until (",
                condition,
                ") is true",
                Flags::OpenBlock,
                substack,
                Flags::CloseBlock
            ),
            S::ControlCreateCloneOf { clone_option } => {
                mvec!("create clone of (", clone_option, ")")
            }

            S::DataShowlist { list } => mvec!("show list '", list, "'"),
            S::DataHidelist { list } => mvec!("hide list '", list, "'"),
            S::DataShowvariable { variable } => mvec!("show variable '", variable, "'"),
            S::DataHidevariable { variable } => mvec!("hide variable '", variable, "'"),
            S::DataSetvariableto { variable, value } => {
                mvec!("set variable '", variable, "' to ", value)
            }
            S::DataChangevariableby { variable, value } => {
                mvec!("change variable '", variable, "' by ", value)
            }
            S::DataAddtolist { list, item } => mvec!("add item (", item, ") to list '", list, "'"),
            S::DataReplaceitemoflist { list, index, item } => mvec!(
                "replace item (",
                index,
                ") of list '",
                list,
                "' with (",
                item,
                ")"
            ),
            S::DataInsertatlist { list, index, item } => mvec!(
                "insert item (",
                item,
                ") at position (",
                index,
                ") of '",
                list,
                "'"
            ),
            S::DataDeleteoflist { list, index } => {
                mvec!("delete position (", index, ") of list '", list, "'")
            }
            S::DataDeletealloflist { list } => {
                mvec!("delete whole list '", list, "'")
            }

            S::EventBroadcast { broadcast_input } => {
                mvec!("send broadcast (", broadcast_input, ")")
            }
            S::EventBroadcastandwait { broadcast_input } => {
                mvec!("send broadcast (", broadcast_input, ") and wait")
            }

            S::LooksHide => mvec!("hide sprite"),
            S::LooksShow => mvec!("show sprite"),
            S::LooksSay { message } => mvec!("say: ", message),
            S::LooksSayforsecs { message, secs } => {
                mvec!("say ", message, " for ", secs, " seconds")
            }
            S::LooksThink { message } => mvec!("think: ", message),
            S::LooksThinkforsecs { message, secs } => {
                mvec!("think (", message, ") for (", secs, ") seconds")
            }
            S::LooksNextcostume => mvec!("switch to next costume"),
            S::LooksNextbackdrop => mvec!("switch to next backdrop"),
            S::LooksSetsizeto { size } => mvec!("set size to (", size, ")"),
            S::LooksChangesizeby { change } => mvec!("change size by (", change, ")"),
            S::LooksSeteffectto { effect, value } => {
                mvec!("set effect '", effect, "' to (", value, ")")
            }
            S::LooksCleargraphiceffects => mvec!("clear graphic effects"),
            S::LooksGotofrontback { front_back } => mvec!("go to layer: '", front_back, "'"),
            S::LooksGoforwardbackwardlayers {
                forward_backward,
                num,
            } => mvec!("go (", num, ") layers '", forward_backward, "'"),
            S::LooksChangeeffectby { effect, change } => {
                mvec!("change effect '", effect, "' by (", change, ")")
            }
            S::LooksSwitchcostumeto { costume } => mvec!("switch costume to '", costume, "'"),
            S::LooksSwitchbackdropto { backdrop } => mvec!("switch backdrop to '", backdrop, "'"),

            S::MotionGoto { to } => mvec!("go to (", to, ")"),
            S::MotionGotoxy { x, y } => mvec!("go to x=(", x, "), y=(", y, ")"),
            S::MotionGlideto { secs, to } => mvec!("glide in (", secs, ") seconds to (", to, ")"),
            S::MotionGlidesecstoxy { secs, x, y } => {
                mvec!("glide in (", secs, ") seconds to x=(", x, "), y=(", y, ")")
            }
            S::MotionSetx { x } => mvec!("go to x=(", x, ")"),
            S::MotionSety { y } => mvec!("go to y=(", y, ")"),
            S::MotionTurnleft { degrees } => mvec!("turn left by (", degrees, ") degrees"),
            S::MotionTurnright { degrees } => mvec!("turn right by (", degrees, ") degrees"),
            S::MotionChangexby { dx } => mvec!("change x by (", dx, ")"),
            S::MotionChangeyby { dy } => mvec!("change y by (", dy, ")"),
            S::MotionMovesteps { steps } => mvec!("move (", steps, ") steps"),
            S::MotionPointtowards { towards } => mvec!("point towards '", towards, "'"),
            S::MotionPointindirection { direction } => {
                mvec!("point in direciton (", direction, ")")
            }
            S::MotionSetrotationstyle { style } => mvec!("set rotation style to (", style, ")"),

            S::SensingAskandwait { question } => mvec!("ask ", question),
            S::SensingSetdragmode { drag_mode } => mvec!("set drag mode to (", drag_mode, ")"),
            S::SoundCleareffects => mvec!("clear sound effects"),
            S::SoundChangeeffectby { effect, value } => {
                mvec!("change effect (", effect, ") by (", value, ")")
            }
            S::SoundStopallsounds => mvec!("stop all sounds"),
            S::SoundSeteffectto { effect, value } => {
                mvec!("set effect (", effect, ") to (", value, ")")
            }
            S::SoundPlay { sound_menu } => mvec!("play sound (", sound_menu, ")"),
            S::SoundPlayuntildone { sound_menu } => {
                mvec!("play sound (", sound_menu, ") until done")
            }
            S::SoundChangevolumeby { volume } => mvec!("change volume by (", volume, ")"),
            S::SoundSetvolumeto { volume } => mvec!("set volume to (", volume, ")"),
        })
    }
    fn expand_event(&self, data: &'a EventBlockKind) -> Vec<FMsg<'a, Self>> {
        use EventBlockKind as E;
        match data {
            E::EventWhenflagclicked => mvec!("when-green-flag-is-clicked"),
            E::EventWhenthisspriteclicked => mvec!("when-this-sprite-is-clicked"),
            E::EventWhenkeypressed { key_option } => {
                mvec!("when-key-'", key_option, "'-is-pressed")
            }
            E::EventWhengreaterthan { value, category } => {
                mvec!("when-value-of-'", category, "'-is-greater-than ", value)
            }
            E::EventWhenbackdropswitchesto { backdrop } => {
                mvec!("when-backdrop-switches-to-'", backdrop, "'")
            }
            E::EventWhenbroadcastreceived { broadcast_option } => {
                mvec!("when-broadcast-'", broadcast_option, "'-received")
            }
        }
    }
}
