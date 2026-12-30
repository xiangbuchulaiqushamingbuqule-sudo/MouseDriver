// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/v3-buttons.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_v3_buttons","mchoseV3ButtonAction",c.func(v_mchoseV3ButtonAction_1,false,None,&[]));
c.define("m_mchose_v3_buttons","mchoseV3ButtonActionName",c.func(v_mchoseV3ButtonActionName_10,false,None,&[]));
c.define("m_mchose_v3_buttons","sameValue",c.func(v_sameValue_20,false,None,&[]));
c.define("m_mchose_v3_buttons","mchoseV3ButtonActionLabels",c.func(v_mchoseV3ButtonActionLabels_26,false,None,&[]));
c.define("m_mchose_v3_buttons","MCHOSE_V3_BUTTON_UNSET",D(255.0));
c.define("m_mchose_v3_buttons","BUTTON_DEFAULT_VALUE",c.obj(&[(S("Left"),c.list(&[D(0.0),D(1.0)])),
(S("Right"),c.list(&[D(0.0),D(2.0)])),
(S("Middle"),c.list(&[D(0.0),D(4.0)])),
(S("Forward"),c.list(&[D(0.0),D(16.0)])),
(S("Back"),c.list(&[D(0.0),D(8.0)])),
(S("DPI"),c.list(&[D(0.0),D(0.0)]))]));
c.define("m_mchose_v3_buttons","MCHOSE_V3_BUTTON_ACTIONS",c.literal("[{\"label\":\"Default\",\"type\":0,\"value\":[],\"group\":\"Basic\"},{\"label\":\"Disabled\",\"type\":254,\"value\":[0,0],\"group\":\"Basic\"},{\"label\":\"Left click\",\"type\":0,\"value\":[0,1],\"group\":\"Mouse\"},{\"label\":\"Right click\",\"type\":0,\"value\":[0,2],\"group\":\"Mouse\"},{\"label\":\"Middle click\",\"type\":0,\"value\":[0,4],\"group\":\"Mouse\"},{\"label\":\"Forward\",\"type\":0,\"value\":[0,16],\"group\":\"Mouse\"},{\"label\":\"Back\",\"type\":0,\"value\":[0,8],\"group\":\"Mouse\"},{\"label\":\"Wheel up\",\"type\":5,\"value\":[0,0],\"group\":\"Mouse\"},{\"label\":\"Wheel down\",\"type\":5,\"value\":[0,1],\"group\":\"Mouse\"},{\"label\":\"DPI +\",\"type\":1,\"value\":[0,0,2],\"group\":\"DPI\"},{\"label\":\"DPI -\",\"type\":1,\"value\":[0,0,3],\"group\":\"DPI\"},{\"label\":\"DPI switch\",\"type\":1,\"value\":[0,0,0],\"group\":\"DPI\"},{\"label\":\"Volume +\",\"type\":20,\"value\":[0,233],\"group\":\"Media\"},{\"label\":\"Volume -\",\"type\":20,\"value\":[0,234],\"group\":\"Media\"},{\"label\":\"Mute\",\"type\":20,\"value\":[0,226],\"group\":\"Media\"},{\"label\":\"Play / Pause\",\"type\":20,\"value\":[0,205],\"group\":\"Media\"},{\"label\":\"Previous track\",\"type\":20,\"value\":[0,182],\"group\":\"Media\"},{\"label\":\"Next track\",\"type\":20,\"value\":[0,181],\"group\":\"Media\"},{\"label\":\"Stop\",\"type\":20,\"value\":[0,183],\"group\":\"Media\"},{\"label\":\"Screen brightness +\",\"type\":20,\"value\":[0,111],\"group\":\"System\"},{\"label\":\"Screen brightness -\",\"type\":20,\"value\":[0,112],\"group\":\"System\"},{\"label\":\"Copy\",\"type\":22,\"value\":[1,6],\"group\":\"System\"},{\"label\":\"Cut\",\"type\":22,\"value\":[1,27],\"group\":\"System\"},{\"label\":\"Paste\",\"type\":22,\"value\":[1,25],\"group\":\"System\"},{\"label\":\"Switch to profile 1\",\"type\":51,\"value\":[0,0],\"group\":\"Profile\"},{\"label\":\"Switch to profile 2\",\"type\":51,\"value\":[0,1],\"group\":\"Profile\"},{\"label\":\"Switch to profile 3\",\"type\":51,\"value\":[0,2],\"group\":\"Profile\"},{\"label\":\"Cycle profiles\",\"type\":51,\"value\":[0,255],\"group\":\"Profile\"},{\"label\":\"- _\",\"type\":17,\"value\":[0,45],\"group\":\"Keyboard\"},{\"label\":\", <\",\"type\":17,\"value\":[0,54],\"group\":\"Keyboard\"},{\"label\":\"; :\",\"type\":17,\"value\":[0,51],\"group\":\"Keyboard\"},{\"label\":\". >\",\"type\":17,\"value\":[0,55],\"group\":\"Keyboard\"},{\"label\":\"' \\\"\",\"type\":17,\"value\":[0,52],\"group\":\"Keyboard\"},{\"label\":\"[ {\",\"type\":17,\"value\":[0,47],\"group\":\"Keyboard\"},{\"label\":\"] }\",\"type\":17,\"value\":[0,48],\"group\":\"Keyboard\"},{\"label\":\"/ ?\",\"type\":17,\"value\":[0,56],\"group\":\"Keyboard\"},{\"label\":\"\\\\ |\",\"type\":17,\"value\":[0,49],\"group\":\"Keyboard\"},{\"label\":\"` ~\",\"type\":17,\"value\":[0,53],\"group\":\"Keyboard\"},{\"label\":\"= +\",\"type\":17,\"value\":[0,46],\"group\":\"Keyboard\"},{\"label\":\"0 )\",\"type\":17,\"value\":[0,39],\"group\":\"Keyboard\"},{\"label\":\"1 !\",\"type\":17,\"value\":[0,30],\"group\":\"Keyboard\"},{\"label\":\"2 @\",\"type\":17,\"value\":[0,31],\"group\":\"Keyboard\"},{\"label\":\"3 #\",\"type\":17,\"value\":[0,32],\"group\":\"Keyboard\"},{\"label\":\"4 $\",\"type\":17,\"value\":[0,33],\"group\":\"Keyboard\"},{\"label\":\"5 %\",\"type\":17,\"value\":[0,34],\"group\":\"Keyboard\"},{\"label\":\"6 ^\",\"type\":17,\"value\":[0,35],\"group\":\"Keyboard\"},{\"label\":\"7 &\",\"type\":17,\"value\":[0,36],\"group\":\"Keyboard\"},{\"label\":\"8 *\",\"type\":17,\"value\":[0,37],\"group\":\"Keyboard\"},{\"label\":\"9 (\",\"type\":17,\"value\":[0,38],\"group\":\"Keyboard\"},{\"label\":\"Caps Lock\",\"type\":17,\"value\":[0,57],\"group\":\"Keyboard\"},{\"label\":\"Num -\",\"type\":17,\"value\":[0,86],\"group\":\"Keyboard\"},{\"label\":\"Num *\",\"type\":17,\"value\":[0,85],\"group\":\"Keyboard\"},{\"label\":\"Num /\",\"type\":17,\"value\":[0,84],\"group\":\"Keyboard\"},{\"label\":\"Num +\",\"type\":17,\"value\":[0,87],\"group\":\"Keyboard\"},{\"label\":\"Num 0\",\"type\":17,\"value\":[0,98],\"group\":\"Keyboard\"},{\"label\":\"Num 1\",\"type\":17,\"value\":[0,89],\"group\":\"Keyboard\"},{\"label\":\"Num 2\",\"type\":17,\"value\":[0,90],\"group\":\"Keyboard\"},{\"label\":\"Num 3\",\"type\":17,\"value\":[0,91],\"group\":\"Keyboard\"},{\"label\":\"Num 4\",\"type\":17,\"value\":[0,92],\"group\":\"Keyboard\"},{\"label\":\"Num 5\",\"type\":17,\"value\":[0,93],\"group\":\"Keyboard\"},{\"label\":\"Num 6\",\"type\":17,\"value\":[0,94],\"group\":\"Keyboard\"},{\"label\":\"Num 7\",\"type\":17,\"value\":[0,95],\"group\":\"Keyboard\"},{\"label\":\"Num 8\",\"type\":17,\"value\":[0,96],\"group\":\"Keyboard\"},{\"label\":\"Num 9\",\"type\":17,\"value\":[0,97],\"group\":\"Keyboard\"},{\"label\":\"Num Del\",\"type\":17,\"value\":[0,99],\"group\":\"Keyboard\"},{\"label\":\"Num Enter\",\"type\":17,\"value\":[0,88],\"group\":\"Keyboard\"},{\"label\":\"Num Lock\",\"type\":17,\"value\":[0,83],\"group\":\"Keyboard\"},{\"label\":\"Print Screen\",\"type\":17,\"value\":[0,70],\"group\":\"Keyboard\"},{\"label\":\"Page Down\",\"type\":17,\"value\":[0,78],\"group\":\"Keyboard\"},{\"label\":\"Page Up\",\"type\":17,\"value\":[0,75],\"group\":\"Keyboard\"},{\"label\":\"Left Windows\",\"type\":17,\"value\":[0,227],\"group\":\"Keyboard\"},{\"label\":\"Right Windows\",\"type\":17,\"value\":[0,231],\"group\":\"Keyboard\"},{\"label\":\"Left Alt\",\"type\":17,\"value\":[0,226],\"group\":\"Keyboard\"},{\"label\":\"Right Alt\",\"type\":17,\"value\":[0,230],\"group\":\"Keyboard\"},{\"label\":\"Left Ctrl\",\"type\":17,\"value\":[0,224],\"group\":\"Keyboard\"},{\"label\":\"Right Ctrl\",\"type\":17,\"value\":[0,228],\"group\":\"Keyboard\"},{\"label\":\"Left Shift\",\"type\":17,\"value\":[0,225],\"group\":\"Keyboard\"},{\"label\":\"Right Shift\",\"type\":17,\"value\":[0,229],\"group\":\"Keyboard\"},{\"label\":\"Scroll Lock\",\"type\":17,\"value\":[0,71],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + -\",\"type\":19,\"value\":[1,45],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + Y\",\"type\":19,\"value\":[1,28],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + =\",\"type\":19,\"value\":[1,46],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + 0\",\"type\":19,\"value\":[1,39],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + C\",\"type\":19,\"value\":[1,6],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + A\",\"type\":19,\"value\":[1,4],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + N\",\"type\":19,\"value\":[1,17],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + X\",\"type\":19,\"value\":[1,27],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + S\",\"type\":19,\"value\":[1,22],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + V\",\"type\":19,\"value\":[1,25],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + Z\",\"type\":19,\"value\":[1,29],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + O\",\"type\":19,\"value\":[1,18],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + T\",\"type\":19,\"value\":[1,23],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + W\",\"type\":19,\"value\":[1,26],\"group\":\"Keyboard\"},{\"label\":\"Alt + Left\",\"type\":19,\"value\":[4,80],\"group\":\"Keyboard\"},{\"label\":\"Alt + Right\",\"type\":19,\"value\":[4,79],\"group\":\"Keyboard\"},{\"label\":\"Win + Tab\",\"type\":19,\"value\":[8,43],\"group\":\"Keyboard\"},{\"label\":\"Win + D\",\"type\":19,\"value\":[8,7],\"group\":\"Keyboard\"},{\"label\":\"Win + Ctrl + Enter\",\"type\":19,\"value\":[9,40],\"group\":\"Keyboard\"},{\"label\":\"Win + T\",\"type\":19,\"value\":[8,23],\"group\":\"Keyboard\"},{\"label\":\"Win + A\",\"type\":19,\"value\":[8,4],\"group\":\"Keyboard\"},{\"label\":\"Win + E\",\"type\":19,\"value\":[8,8],\"group\":\"Keyboard\"},{\"label\":\"Win + I\",\"type\":19,\"value\":[8,12],\"group\":\"Keyboard\"},{\"label\":\"Win + L\",\"type\":19,\"value\":[8,15],\"group\":\"Keyboard\"},{\"label\":\"Win + K\",\"type\":19,\"value\":[8,14],\"group\":\"Keyboard\"},{\"label\":\"Win + B\",\"type\":19,\"value\":[8,5],\"group\":\"Keyboard\"},{\"label\":\"Win + G\",\"type\":19,\"value\":[8,10],\"group\":\"Keyboard\"},{\"label\":\"Win + R\",\"type\":19,\"value\":[8,21],\"group\":\"Keyboard\"},{\"label\":\"Win + S\",\"type\":19,\"value\":[8,22],\"group\":\"Keyboard\"},{\"label\":\"Win + U\",\"type\":19,\"value\":[8,24],\"group\":\"Keyboard\"},{\"label\":\"Win + X\",\"type\":19,\"value\":[8,27],\"group\":\"Keyboard\"},{\"label\":\"Win + .\",\"type\":19,\"value\":[8,55],\"group\":\"Keyboard\"},{\"label\":\"Win + =\",\"type\":19,\"value\":[8,46],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + Shift + Esc\",\"type\":19,\"value\":[3,41],\"group\":\"Keyboard\"},{\"label\":\"Ctrl + Esc\",\"type\":19,\"value\":[1,41],\"group\":\"Keyboard\"},{\"label\":\"Alt + Tab\",\"type\":19,\"value\":[4,43],\"group\":\"Keyboard\"},{\"label\":\"Alt + F4\",\"type\":19,\"value\":[4,61],\"group\":\"Keyboard\"},{\"label\":\"Alt + Esc\",\"type\":19,\"value\":[4,41],\"group\":\"Keyboard\"},{\"label\":\"A\",\"type\":17,\"value\":[0,4],\"group\":\"Keyboard\"},{\"label\":\"B\",\"type\":17,\"value\":[0,5],\"group\":\"Keyboard\"},{\"label\":\"C\",\"type\":17,\"value\":[0,6],\"group\":\"Keyboard\"},{\"label\":\"D\",\"type\":17,\"value\":[0,7],\"group\":\"Keyboard\"},{\"label\":\"E\",\"type\":17,\"value\":[0,8],\"group\":\"Keyboard\"},{\"label\":\"F\",\"type\":17,\"value\":[0,9],\"group\":\"Keyboard\"},{\"label\":\"G\",\"type\":17,\"value\":[0,10],\"group\":\"Keyboard\"},{\"label\":\"H\",\"type\":17,\"value\":[0,11],\"group\":\"Keyboard\"},{\"label\":\"I\",\"type\":17,\"value\":[0,12],\"group\":\"Keyboard\"},{\"label\":\"J\",\"type\":17,\"value\":[0,13],\"group\":\"Keyboard\"},{\"label\":\"K\",\"type\":17,\"value\":[0,14],\"group\":\"Keyboard\"},{\"label\":\"L\",\"type\":17,\"value\":[0,15],\"group\":\"Keyboard\"},{\"label\":\"M\",\"type\":17,\"value\":[0,16],\"group\":\"Keyboard\"},{\"label\":\"N\",\"type\":17,\"value\":[0,17],\"group\":\"Keyboard\"},{\"label\":\"O\",\"type\":17,\"value\":[0,18],\"group\":\"Keyboard\"},{\"label\":\"P\",\"type\":17,\"value\":[0,19],\"group\":\"Keyboard\"},{\"label\":\"Q\",\"type\":17,\"value\":[0,20],\"group\":\"Keyboard\"},{\"label\":\"R\",\"type\":17,\"value\":[0,21],\"group\":\"Keyboard\"},{\"label\":\"S\",\"type\":17,\"value\":[0,22],\"group\":\"Keyboard\"},{\"label\":\"T\",\"type\":17,\"value\":[0,23],\"group\":\"Keyboard\"},{\"label\":\"U\",\"type\":17,\"value\":[0,24],\"group\":\"Keyboard\"},{\"label\":\"V\",\"type\":17,\"value\":[0,25],\"group\":\"Keyboard\"},{\"label\":\"W\",\"type\":17,\"value\":[0,26],\"group\":\"Keyboard\"},{\"label\":\"X\",\"type\":17,\"value\":[0,27],\"group\":\"Keyboard\"},{\"label\":\"Y\",\"type\":17,\"value\":[0,28],\"group\":\"Keyboard\"},{\"label\":\"Z\",\"type\":17,\"value\":[0,29],\"group\":\"Keyboard\"},{\"label\":\"F1\",\"type\":17,\"value\":[0,58],\"group\":\"Keyboard\"},{\"label\":\"F2\",\"type\":17,\"value\":[0,59],\"group\":\"Keyboard\"},{\"label\":\"F3\",\"type\":17,\"value\":[0,60],\"group\":\"Keyboard\"},{\"label\":\"F4\",\"type\":17,\"value\":[0,61],\"group\":\"Keyboard\"},{\"label\":\"F5\",\"type\":17,\"value\":[0,62],\"group\":\"Keyboard\"},{\"label\":\"F6\",\"type\":17,\"value\":[0,63],\"group\":\"Keyboard\"},{\"label\":\"F7\",\"type\":17,\"value\":[0,64],\"group\":\"Keyboard\"},{\"label\":\"F8\",\"type\":17,\"value\":[0,65],\"group\":\"Keyboard\"},{\"label\":\"F9\",\"type\":17,\"value\":[0,66],\"group\":\"Keyboard\"},{\"label\":\"F10\",\"type\":17,\"value\":[0,67],\"group\":\"Keyboard\"},{\"label\":\"F11\",\"type\":17,\"value\":[0,68],\"group\":\"Keyboard\"},{\"label\":\"F12\",\"type\":17,\"value\":[0,69],\"group\":\"Keyboard\"},{\"label\":\"Enter\",\"type\":17,\"value\":[0,40],\"group\":\"Keyboard\"},{\"label\":\"Esc\",\"type\":17,\"value\":[0,41],\"group\":\"Keyboard\"},{\"label\":\"Backspace\",\"type\":17,\"value\":[0,42],\"group\":\"Keyboard\"},{\"label\":\"Tab\",\"type\":17,\"value\":[0,43],\"group\":\"Keyboard\"},{\"label\":\"Space\",\"type\":17,\"value\":[0,44],\"group\":\"Keyboard\"},{\"label\":\"Insert\",\"type\":17,\"value\":[0,73],\"group\":\"Keyboard\"},{\"label\":\"Home\",\"type\":17,\"value\":[0,74],\"group\":\"Keyboard\"},{\"label\":\"Delete\",\"type\":17,\"value\":[0,76],\"group\":\"Keyboard\"},{\"label\":\"End\",\"type\":17,\"value\":[0,77],\"group\":\"Keyboard\"},{\"label\":\"Right\",\"type\":17,\"value\":[0,79],\"group\":\"Keyboard\"},{\"label\":\"Left\",\"type\":17,\"value\":[0,80],\"group\":\"Keyboard\"},{\"label\":\"Down\",\"type\":17,\"value\":[0,81],\"group\":\"Keyboard\"},{\"label\":\"Up\",\"type\":17,\"value\":[0,82],\"group\":\"Keyboard\"},{\"label\":\"Menu\",\"type\":17,\"value\":[0,101],\"group\":\"Keyboard\"}]")?);
Ok(U)
}
// callback @ 228
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_3=caps[0];
let v_entry_8=Cell::new(U);
store(&v_entry_8,arg(args,0));
Ok({let left=B(c.eq(c.get(v_entry_8.get(),S("label"))?,c.val(v_label_3)));if c.truth(left){B(!c.eq(c.get(v_entry_8.get(),S("label"))?,S("Default")))}else{left}})
}
// mchoseV3ButtonAction @ 223
fn v_mchoseV3ButtonAction_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_2=Cell::new(U);
let v_label_3=c.slot(U);
store(&v_button_2,arg(args,0));
c.assign(v_label_3,arg(args,1));
{
let v_action_4=Cell::new(U);
if c.truth(B(c.eq(c.val(v_label_3),S("Default")))){{
let v_value_5=Cell::new(U);
store(&v_value_5,c.get(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"BUTTON_DEFAULT_VALUE")?,v_button_2.get())?);
return Ok({if c.truth(v_value_5.get()){c.obj(&[(S("type"),D(0.0)),
(S("value"),c.list(&{let mut v_v_6=Vec::new();v_v_6.extend(c.items(v_value_5.get())?);v_v_6}))])}else{Null}});
}}
store(&v_action_4,c.method(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"MCHOSE_V3_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_7,false,Some(this),&[v_label_3])])?);
return Ok({if c.truth(v_action_4.get()){c.obj(&[(S("type"),c.get(v_action_4.get(),S("type"))?),
(S("value"),c.list(&{let mut v_v_9=Vec::new();v_v_9.extend(c.items(c.get(v_action_4.get(),S("value"))?)?);v_v_9}))])}else{Null}});
}
Ok(U)
}
// callback @ 243
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_12=caps[0];
let v_entry_17=Cell::new(U);
store(&v_entry_17,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_entry_17.get(),S("type"))?,c.get(c.val(v_action_12),S("type"))?));if c.truth(left){B(!c.eq(c.get(v_entry_17.get(),S("label"))?,S("Default")))}else{left}};if c.truth(left){c.call(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"sameValue")?,U,&[c.get(v_entry_17.get(),S("value"))?,c.get(c.val(v_action_12),S("value"))?])?}else{left}})
}
// callback @ 248
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_19=Cell::new(U);
store(&v_byte_19,arg(args,0));
Ok(c.method(c.method(v_byte_19.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// mchoseV3ButtonActionName @ 237
fn v_mchoseV3ButtonActionName_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_11=Cell::new(U);
let v_action_12=c.slot(U);
store(&v_button_11,arg(args,0));
c.assign(v_action_12,arg(args,1));
{
let v_factory_13=Cell::new(U);
let v_match_14=Cell::new(U);
let v_value_15=Cell::new(U);
if c.truth(B(c.eq(c.get(c.val(v_action_12),S("type"))?,c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"MCHOSE_V3_BUTTON_UNSET")?))){return Ok(S("Not set"));}
store(&v_factory_13,c.get(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"BUTTON_DEFAULT_VALUE")?,v_button_11.get())?);
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_action_12),S("type"))?,D(0.0)));if c.truth(left){v_factory_13.get()}else{left}};if c.truth(left){c.call(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"sameValue")?,U,&[c.get(c.val(v_action_12),S("value"))?,v_factory_13.get()])?}else{left}}){return Ok(S("Default"));}
store(&v_match_14,c.method(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"MCHOSE_V3_BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_16,false,Some(this),&[v_action_12])])?);
if c.truth(v_match_14.get()){return Ok(c.get(v_match_14.get(),S("label"))?);}
store(&v_value_15,c.method(c.method(c.get(c.val(v_action_12),S("value"))?,S("map"),&[c.func(v_callback_18,false,Some(this),&[])])?,S("join"),&[S("")])?);
return Ok(c.concat(&[S("Unknown (0x"),c.method(c.method(c.get(c.val(v_action_12),S("type"))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(""),v_value_15.get(),S(")")]));
}
Ok(U)
}
// callback @ 252
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_b_22=caps[0];
let v_byte_24=Cell::new(U);
let v_index_25=Cell::new(U);
store(&v_byte_24,arg(args,0));
store(&v_index_25,arg(args,1));
Ok(B(c.eq(v_byte_24.get(),c.get(c.val(v_b_22),v_index_25.get())?)))
}
// sameValue @ 251
fn v_sameValue_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_21=Cell::new(U);
let v_b_22=c.slot(U);
store(&v_a_21,arg(args,0));
c.assign(v_b_22,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_a_21.get(),S("length"))?,c.get(c.val(v_b_22),S("length"))?));if c.truth(left){c.method(v_a_21.get(),S("every"),&[c.func(v_callback_23,false,Some(this),&[v_b_22])])?}else{left}});
}
Ok(U)
}
// callback @ 256
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_28=Cell::new(U);
store(&v_action_28,arg(args,0));
Ok(c.get(v_action_28.get(),S("label"))?)
}
// mchoseV3ButtonActionLabels @ 255
fn v_mchoseV3ButtonActionLabels_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_mchose_v3_buttons",super::m_mchose_v3_buttons::init,"MCHOSE_V3_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_27,false,Some(this),&[])])?);
}
Ok(U)
}
