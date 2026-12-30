// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// ajazz/aj200p.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_ajazz_aj200p","aj200pInteger",c.func(v_aj200pInteger_1,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pEncode",c.func(v_aj200pEncode_6,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeReply",c.func(v_aj200pDecodeReply_14,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeRate",c.func(v_aj200pDecodeRate_20,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pEncodeRate",c.func(v_aj200pEncodeRate_23,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pColor",c.func(v_aj200pColor_26,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pColorBytes",c.func(v_aj200pColorBytes_31,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pVersion",c.func(v_aj200pVersion_35,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeInfo",c.func(v_aj200pDecodeInfo_38,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeSettings",c.func(v_aj200pDecodeSettings_41,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeDpi",c.func(v_aj200pDecodeDpi_43,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pPatchDpi",c.func(v_aj200pPatchDpi_50,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pDecodeKeys",c.func(v_aj200pDecodeKeys_62,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pFindAction",c.func(v_aj200pFindAction_67,false,None,&[]));
c.define("m_ajazz_aj200p","aj200pBindingLabel",c.func(v_aj200pBindingLabel_72,false,None,&[]));
c.define("m_ajazz_aj200p","AJ200P_VENDOR_ID",D(13884.0));
c.define("m_ajazz_aj200p","AJ200P_USAGE_PAGE",D(65440.0));
c.define("m_ajazz_aj200p","AJ200P_USAGE",D(2.0));
c.define("m_ajazz_aj200p","AJ200P_OUTPUT_REPORT_ID",D(11.0));
c.define("m_ajazz_aj200p","AJ200P_REPORT_BYTES",D(127.0));
c.define("m_ajazz_aj200p","AJ200P_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_ajazz_aj200p","RATE_CODES",c.list(&[D(8.0),D(4.0),D(2.0),D(1.0),D(16.0),D(32.0),D(64.0)]));
c.define("m_ajazz_aj200p","AJ200P_SLEEP_SECONDS",c.list(&[D(10.0),D(30.0),D(60.0),D(120.0),D(180.0),D(300.0),D(900.0),D(1800.0)]));
c.define("m_ajazz_aj200p","AJ200P_BUTTON_NAMES",c.list(&[S("Left"),S("Middle"),S("Right"),S("Backward"),S("Forward"),S("Bottom"),S("Scroll up"),S("Scroll down"),S("Tilt left"),S("Tilt right")]));
c.define("m_ajazz_aj200p","AJ200P_BUTTON_SLOTS",c.list(&[D(0.0),D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(7.0),D(8.0),D(9.0),D(10.0)]));
c.define("m_ajazz_aj200p","AJ200P_COMMAND",c.obj(&[(S("info"),D(19.0)),
(S("keys"),D(21.0)),
(S("setKeys"),D(22.0)),
(S("settings"),D(23.0)),
(S("setSettings"),D(24.0)),
(S("dpi"),D(25.0)),
(S("setDpi"),D(26.0)),
(S("profile"),D(33.0))]));
c.define("m_ajazz_aj200p","actions",c.list(&[]));
c.define("m_ajazz_aj200p","add",c.func(v_callback_80,false,Some(this),&[]));
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Disabled"),D(0.0)])?;
{'v_loop_87: for elem in c.items(c.list(&[c.list(&[S("Left click"),D(1.0)]),c.list(&[S("Right click"),D(2.0)]),c.list(&[S("Middle click"),D(4.0)]),c.list(&[S("Backward"),D(8.0)]),c.list(&[S("Forward"),D(16.0)])]))?{c.step()?;let v_label_88=Cell::new(U);
let v_mask_89=Cell::new(U);let v_v_90=elem;store(&v_label_88,c.get(v_v_90,D(0.0))?);store(&v_mask_89,c.get(v_v_90,D(1.0))?);'v_loop_87_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[v_label_88.get(),D(1.0),v_mask_89.get()])?;}}}
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("DPI loop"),D(2.0),D(1.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("DPI+"),D(2.0),D(2.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("DPI-"),D(2.0),D(3.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Tilt left"),D(3.0),D(1.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Tilt right"),D(3.0),D(2.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Scroll up"),D(9.0),D(1.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Scroll down"),D(9.0),D(2.0)])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Cycle profiles"),D(8.0),D(255.0)])?;
{let v_i_92=Cell::new(U);store(&v_i_92,D(0.0));'v_loop_91: while c.truth(B(c.cmp(v_i_92.get(),D(5.0))<0.0)){c.step()?;'v_loop_91_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[c.concat(&[S("Profile "),c.add(v_i_92.get(),D(1.0)),S("")]),D(8.0),v_i_92.get()])?;}let _={let old=v_i_92.get();let new=c.add(old,D(1.0));store(&v_i_92,new);old};}}
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[S("Cycle polling rate"),D(7.0)])?;
{'v_loop_93: for elem in c.items(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_RATES")?)?{c.step()?;let v_hz_94=Cell::new(U);store(&v_hz_94,elem);'v_loop_93_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[c.concat(&[S("Polling rate "),v_hz_94.get(),S(" Hz")]),D(7.0),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pEncodeRate")?,U,&[v_hz_94.get()])?])?;}}}
{'v_loop_95: for elem in c.items(c.literal("[[\"Mute\",226],[\"Volume up\",233],[\"Volume down\",234],[\"Play / pause\",205],[\"Next track\",181],[\"Previous track\",182],[\"Stop\",183],[\"Browser back\",548],[\"Browser forward\",549],[\"Browser home\",547],[\"Brightness up\",111],[\"Brightness down\",112],[\"Media player\",387],[\"Mail\",394],[\"Search\",545],[\"Refresh\",551],[\"Browser stop\",550],[\"Calculator\",402],[\"My Computer\",404]]")?)?{c.step()?;let v_label_96=Cell::new(U);
let v_usage_97=Cell::new(U);let v_v_98=elem;store(&v_label_96,c.get(v_v_98,D(0.0))?);store(&v_usage_97,c.get(v_v_98,D(1.0))?);'v_loop_95_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[v_label_96.get(),D(10.0),D((c.int(v_usage_97.get())&c.int(D(255.0)))as f64),D((c.int(v_usage_97.get())>>(c.int(D(8.0))&31))as f64)])?;}}}
{let v_i_100=Cell::new(U);store(&v_i_100,D(0.0));'v_loop_99: while c.truth(B(c.cmp(v_i_100.get(),D(26.0))<0.0)){c.step()?;'v_loop_99_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[c.method(c.global("String"),S("fromCharCode"),&[c.add(D(65.0),v_i_100.get())])?,D(11.0),c.add(D(4.0),v_i_100.get())])?;}let _={let old=v_i_100.get();let new=c.add(old,D(1.0));store(&v_i_100,new);old};}}
{let v_i_102=Cell::new(U);store(&v_i_102,D(0.0));'v_loop_101: while c.truth(B(c.cmp(v_i_102.get(),D(10.0))<0.0)){c.step()?;'v_loop_101_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[c.call(c.global("String"),U,&[D(c.num(c.add(v_i_102.get(),D(1.0)))%c.num(D(10.0)))])?,D(11.0),c.add(D(30.0),v_i_102.get())])?;}let _={let old=v_i_102.get();let new=c.add(old,D(1.0));store(&v_i_102,new);old};}}
{let v_i_104=Cell::new(U);store(&v_i_104,D(0.0));'v_loop_103: while c.truth(B(c.cmp(v_i_104.get(),D(12.0))<0.0)){c.step()?;'v_loop_103_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[c.concat(&[S("F"),c.add(v_i_104.get(),D(1.0)),S("")]),D(11.0),c.add(D(58.0),v_i_104.get())])?;}let _={let old=v_i_104.get();let new=c.add(old,D(1.0));store(&v_i_104,new);old};}}
{'v_loop_105: for elem in c.items(c.literal("[[\"Enter\",40],[\"Escape\",41],[\"Backspace\",42],[\"Tab\",43],[\"Space\",44],[\"-\",45],[\"=\",46],[\"[\",47],[\"]\",48],[\"\\\\\",49],[\";\",51],[\"'\",52],[\"`\",53],[\",\",54],[\".\",55],[\"/\",56],[\"Caps Lock\",57],[\"Print Screen\",70],[\"Scroll Lock\",71],[\"Pause\",72],[\"Insert\",73],[\"Home\",74],[\"Page Up\",75],[\"Delete\",76],[\"End\",77],[\"Page Down\",78],[\"Arrow right\",79],[\"Arrow left\",80],[\"Arrow down\",81],[\"Arrow up\",82],[\"Num Lock\",83],[\"Numpad /\",84],[\"Numpad *\",85],[\"Numpad -\",86],[\"Numpad +\",87],[\"Numpad 1\",89],[\"Numpad 2\",90],[\"Numpad 3\",91],[\"Numpad 4\",92],[\"Numpad 5\",93],[\"Numpad 6\",94],[\"Numpad 7\",95],[\"Numpad 8\",96],[\"Numpad 9\",97],[\"Numpad 0\",98],[\"Numpad .\",99]]")?)?{c.step()?;let v_label_106=Cell::new(U);
let v_usage_107=Cell::new(U);let v_v_108=elem;store(&v_label_106,c.get(v_v_108,D(0.0))?);store(&v_usage_107,c.get(v_v_108,D(1.0))?);'v_loop_105_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[v_label_106.get(),D(11.0),v_usage_107.get()])?;}}}
{'v_loop_109: for elem in c.items(c.method(c.list(&[S("Left Ctrl"),S("Left Shift"),S("Left Alt"),S("Left Windows"),S("Right Ctrl"),S("Right Shift"),S("Right Alt"),S("Right Windows")]),S("entries"),&[])?)?{c.step()?;let v_i_110=Cell::new(U);
let v_label_111=Cell::new(U);let v_v_112=elem;store(&v_i_110,c.get(v_v_112,D(0.0))?);store(&v_label_111,c.get(v_v_112,D(1.0))?);'v_loop_109_next: {let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"add")?,U,&[v_label_111.get(),D(11.0),c.add(D(224.0),v_i_110.get()),D(8.0)])?;}}}
c.define("m_ajazz_aj200p","AJ200P_ACTIONS",c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"actions")?);
Ok(U)
}
// aj200pInteger @ 41
fn v_aj200pInteger_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_name_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_name_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_name_5.get(),S(" must be an integer from "),v_min_3.get(),S(" to "),v_max_4.get(),S(".")])])?);
}}
return Ok(v_value_2.get());
}
Ok(U)
}
// aj200pEncode @ 47
fn v_aj200pEncode_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_7=Cell::new(U);
let v_payload_8=Cell::new(U);
store(&v_command_7,arg(args,0));
let v_v_9=arg(args,1);store(&v_payload_8,if v_v_9.undef(){c.list(&[])}else{v_v_9});
{
let v_lengths_10=Cell::new(U);
let v_body_11=Cell::new(U);
store(&v_lengths_10,c.obj(&[(S("19"),c.list(&[D(0.0)])),
(S("21"),c.list(&[D(0.0)])),
(S("22"),c.list(&[D(21.0),D(33.0)])),
(S("23"),c.list(&[D(0.0)])),
(S("24"),c.list(&[D(30.0),D(31.0),D(38.0),D(39.0)])),
(S("25"),c.list(&[D(0.0)])),
(S("26"),c.list(&[D(48.0),D(64.0)])),
(S("33"),c.list(&[D(1.0)]))]));
if c.truth({let left=B(!c.truth(B(c.has(v_command_7.get(),v_lengths_10.get()))));if !c.truth(left){B(!c.truth(c.method(c.get(v_lengths_10.get(),v_command_7.get())?,S("includes"),&[c.get(v_payload_8.get(),S("length"))?])?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Invalid AJ200P command or payload length.")])?);}
store(&v_body_11,c.new_(c.global("Uint8Array"),&[c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_REPORT_BYTES")?])?);
let _={let obj=v_body_11.get();let key=D(0.0);c.set(obj,key,v_command_7.get())?};
let _={let obj=v_body_11.get();let key=D(1.0);c.set(obj,key,c.get(v_payload_8.get(),S("length"))?)?};
{let v_i_13=Cell::new(U);store(&v_i_13,D(0.0));'v_loop_12: while c.truth(B(c.cmp(v_i_13.get(),c.get(v_payload_8.get(),S("length"))?)<0.0)){c.step()?;'v_loop_12_next: {let _={let obj=v_body_11.get();let key=c.add(v_i_13.get(),D(2.0));c.set(obj,key,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(v_payload_8.get(),v_i_13.get())?,D(0.0),D(255.0),S("Payload byte")])?)?};}let _={let old=v_i_13.get();let new=c.add(old,D(1.0));store(&v_i_13,new);old};}}
if c.truth(B(c.eq(v_command_7.get(),c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("profile"))?))){let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(v_payload_8.get(),D(0.0))?,D(0.0),D(4.0),S("Profile index")])?;}
return Ok(v_body_11.get());
}
Ok(U)
}
// aj200pDecodeReply @ 70
fn v_aj200pDecodeReply_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_15=Cell::new(U);
let v_body_16=Cell::new(U);
let v_command_17=Cell::new(U);
store(&v_reportId_15,arg(args,0));
store(&v_body_16,arg(args,1));
store(&v_command_17,arg(args,2));
{
let v_length_18=Cell::new(U);
let v_required_19=Cell::new(U);
if c.truth({let left={let left=B(!c.eq(v_reportId_15.get(),D(10.0)));if c.truth(left){B(!c.eq(v_reportId_15.get(),D(11.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_16.get(),D(0.0))?,v_command_17.get()))}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(c.get(v_body_16.get(),S("length"))?,D(3.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Truncated AJ200P response.")])?);}
if c.truth(B(!c.eq(c.get(v_body_16.get(),D(2.0))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("AJ200P command 0x"),c.method(v_command_17.get(),S("toString"),&[D(16.0)])?,S(" failed (status "),c.get(v_body_16.get(),D(2.0))?,S(").")])])?);}
store(&v_length_18,{if c.truth(B(c.eq(v_command_17.get(),c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_COMMAND")?,S("dpi"))?))){c.get(v_body_16.get(),D(1.0))?}else{D(c.num(c.get(v_body_16.get(),D(1.0))?)-c.num(D(1.0)))}});
store(&v_required_19,c.obj(&[(S("19"),c.list(&[D(54.0)])),
(S("21"),c.list(&[D(21.0),D(33.0)])),
(S("23"),c.list(&[D(30.0),D(31.0),D(38.0),D(39.0)])),
(S("25"),c.list(&[D(48.0),D(64.0)]))]));
if c.truth({let left={let left=B(c.cmp(v_length_18.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_body_16.get(),S("length"))?,c.add(D(3.0),v_length_18.get()))<0.0)}else{left}};if !c.truth(left){{let left=B(!c.eq(c.get(v_required_19.get(),v_command_17.get())?,U));if c.truth(left){B(!c.truth(c.method(c.get(v_required_19.get(),v_command_17.get())?,S("includes"),&[v_length_18.get()])?))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unsupported or truncated AJ200P response layout.")])?);
}}
return Ok(c.method(v_body_16.get(),S("slice"),&[D(3.0),c.add(D(3.0),v_length_18.get())])?);
}
Ok(U)
}
// aj200pDecodeRate @ 92
fn v_aj200pDecodeRate_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_21=Cell::new(U);
store(&v_code_21,arg(args,0));
{
let v_index_22=Cell::new(U);
store(&v_index_22,c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"RATE_CODES")?,S("indexOf"),&[v_code_21.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_22.get(),D(0.0))<0.0)){Null}else{c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_RATES")?,v_index_22.get())?}});
}
Ok(U)
}
// aj200pEncodeRate @ 96
fn v_aj200pEncodeRate_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_24=Cell::new(U);
store(&v_hz_24,arg(args,0));
{
let v_index_25=Cell::new(U);
store(&v_index_25,c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_RATES")?,S("indexOf"),&[v_hz_24.get()])?);
if c.truth(B(c.cmp(v_index_25.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported AJ200P polling rate.")])?);}
return Ok(c.get(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"RATE_CODES")?,v_index_25.get())?);
}
Ok(U)
}
// callback @ 103
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_27=caps[0];
let v_offset_28=caps[1];
let v_n_30=Cell::new(U);
store(&v_n_30,arg(args,0));
Ok(c.method(c.method(c.get(c.val(v_data_27),c.add(c.val(v_offset_28),v_n_30.get()))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// aj200pColor @ 102
fn v_aj200pColor_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_27=c.slot(U);
let v_offset_28=c.slot(U);
c.assign(v_data_27,arg(args,0));
c.assign(v_offset_28,arg(args,1));
{

return Ok(c.add(S("#"),c.method(c.method(c.list(&[D(0.0),D(1.0),D(2.0)]),S("map"),&[c.func(v_callback_29,false,Some(this),&[v_data_27,v_offset_28])])?,S("join"),&[S("")])?));
}
Ok(U)
}
// callback @ 108
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_color_32=caps[0];
let v_offset_34=Cell::new(U);
store(&v_offset_34,arg(args,0));
Ok(c.method(c.global("Number"),S("parseInt"),&[c.method(c.val(v_color_32),S("slice"),&[v_offset_34.get(),c.add(v_offset_34.get(),D(2.0))])?,D(16.0)])?)
}
// aj200pColorBytes @ 105
fn v_aj200pColorBytes_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_32=c.slot(U);
c.assign(v_color_32,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[c.val(v_color_32)])?))){return Err(c.new_(c.global("RangeError"),&[S("Expected an RGB colour in #rrggbb format.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(c.list(&[D(1.0),D(3.0),D(5.0)]),S("map"),&[c.func(v_callback_33,false,Some(this),&[v_color_32])])?])?);
}
Ok(U)
}
// aj200pVersion @ 110
fn v_aj200pVersion_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lo_36=Cell::new(U);
let v_hi_37=Cell::new(U);
store(&v_lo_36,arg(args,0));
store(&v_hi_37,arg(args,1));
{

return Ok(c.concat(&[S(""),v_hi_37.get(),S("."),D((c.int(v_lo_36.get())>>(c.int(D(4.0))&31))as f64),S("."),D((c.int(v_lo_36.get())&c.int(D(15.0)))as f64),S("")]));
}
Ok(U)
}
// aj200pDecodeInfo @ 113
fn v_aj200pDecodeInfo_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_39=Cell::new(U);
store(&v_data_39,arg(args,0));
{
let v_wireless_40=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_data_39.get(),S("length"))?,D(54.0)))){return Err(c.new_(c.global("Error"),&[S("Unsupported AJ200P identity layout.")])?);}
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(v_data_39.get(),D(17.0))?,D(0.0),D(4.0),S("Active profile")])?;
store(&v_wireless_40,B(c.eq(c.get(v_data_39.get(),D(16.0))?,D(1.0))));
return Ok(c.obj(&[(S("profile"),c.add(c.get(v_data_39.get(),D(17.0))?,D(1.0))),
(S("wireless"),v_wireless_40.get()),
(S("receiverVersion"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pVersion")?,U,&[c.get(v_data_39.get(),D(7.0))?,c.get(v_data_39.get(),D(8.0))?])?),
(S("mouseVersion"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pVersion")?,U,&[c.get(v_data_39.get(),D(9.0))?,c.get(v_data_39.get(),D(10.0))?])?),
(S("battery"),{if c.truth(B(c.cmp(c.get(v_data_39.get(),D(14.0))?,D(100.0))<=0.0)){c.get(v_data_39.get(),D(14.0))?}else{Null}}),
(S("charging"),{let left={let left=B(!c.truth(v_wireless_40.get()));if c.truth(left){B(c.eq(c.get(v_data_39.get(),D(13.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_data_39.get(),D(14.0))?,D(100.0))<0.0)}else{left}})]));
}
Ok(U)
}
// aj200pDecodeSettings @ 128
fn v_aj200pDecodeSettings_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_42=Cell::new(U);
store(&v_data_42,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(30.0),D(31.0),D(38.0),D(39.0)]),S("includes"),&[c.get(v_data_42.get(),S("length"))?])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported AJ200P settings layout.")])?);}
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(v_data_42.get(),D(2.0))?,D(1.0),D(8.0),S("DPI stage count")])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[c.get(v_data_42.get(),D(3.0))?,D(0.0),D(c.num(c.get(v_data_42.get(),D(2.0))?)-c.num(D(1.0))),S("Active DPI stage")])?;
return Ok(c.obj(&[(S("raw"),c.method(v_data_42.get(),S("slice"),&[])?),
(S("wirelessRate"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeRate")?,U,&[c.get(v_data_42.get(),D(0.0))?])?),
(S("wiredRate"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeRate")?,U,&[c.get(v_data_42.get(),D(1.0))?])?),
(S("count"),c.get(v_data_42.get(),D(2.0))?),
(S("active"),c.get(v_data_42.get(),D(3.0))?),
(S("lod"),c.get(v_data_42.get(),D(6.0))?),
(S("debounce"),c.get(v_data_42.get(),D(7.0))?),
(S("motionSync"),B(c.eq(c.get(v_data_42.get(),D(8.0))?,D(1.0)))),
(S("angleSnapping"),B(c.eq(c.get(v_data_42.get(),D(10.0))?,D(1.0)))),
(S("ripple"),c.get(v_data_42.get(),D(11.0))?),
(S("performanceMode"),{if c.truth(B(c.eq(c.get(v_data_42.get(),D(15.0))?,D(0.0)))){B(true)}else{{if c.truth(B(c.eq(c.get(v_data_42.get(),D(15.0))?,D(1.0)))){B(false)}else{Null}}}}),
(S("sleepSeconds"),D(c.num(c.get(v_data_42.get(),D(25.0))?)*c.num(D(10.0)))),
(S("deepSleepSeconds"),D(c.num(c.get(v_data_42.get(),D(26.0))?)*c.num(D(10.0)))),
(S("color"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColor")?,U,&[v_data_42.get(),D(21.0)])?),
(S("effect"),c.get(v_data_42.get(),D(27.0))?),
(S("brightness"),c.get(v_data_42.get(),D(28.0))?),
(S("speed"),c.get(v_data_42.get(),D(29.0))?)]));
}
Ok(U)
}
// callback @ 158
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stride_45=caps[0];
let v_data_44=caps[1];
let v___47=Cell::new(U);
let v_stage_48=Cell::new(U);
store(&v___47,arg(args,0));
store(&v_stage_48,arg(args,1));
{
let v_offset_49=Cell::new(U);
store(&v_offset_49,D(c.num(v_stage_48.get())*c.num(c.val(v_stride_45))));
if c.truth(B(c.eq(c.val(v_stride_45),D(6.0)))){return Ok(c.obj(&[(S("x"),D(c.num(c.add(c.add(c.get(c.val(v_data_44),v_offset_49.get())?,D((c.int(D((c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(2.0)))?)>>(c.int(D(6.0))&31))as f64))<<(c.int(D(8.0))&31))as f64)),D(1.0)))*c.num(D(50.0)))),
(S("y"),D(c.num(c.add(c.add(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(1.0)))?,D((c.int(D((c.int(D((c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(2.0)))?)>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64)),D(1.0)))*c.num(D(50.0)))),
(S("color"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColor")?,U,&[c.val(v_data_44),c.add(v_offset_49.get(),D(3.0))])?)]));}
return Ok(c.obj(&[(S("x"),D((c.int(D((c.int(D((c.int(D((c.int(c.get(c.val(v_data_44),v_offset_49.get())?)&c.int(D(15.0)))as f64))<<(c.int(D(16.0))&31))as f64))|c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(1.0)))?))as f64))|c.int(D((c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(2.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("y"),D((c.int(D((c.int(D((c.int(D((c.int(c.get(c.val(v_data_44),v_offset_49.get())?)>>(c.int(D(4.0))&31))as f64))<<(c.int(D(16.0))&31))as f64))|c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(3.0)))?))as f64))|c.int(D((c.int(c.get(c.val(v_data_44),c.add(v_offset_49.get(),D(4.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("color"),c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColor")?,U,&[c.val(v_data_44),c.add(v_offset_49.get(),D(5.0))])?)]));
}
Ok(U)
}
// aj200pDecodeDpi @ 154
fn v_aj200pDecodeDpi_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_44=c.slot(U);
c.assign(v_data_44,arg(args,0));
{
let v_stride_45=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(c.val(v_data_44),S("length"))?,D(64.0)));if c.truth(left){B(!c.eq(c.get(c.val(v_data_44),S("length"))?,D(48.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unsupported AJ200P DPI layout.")])?);}
c.assign(v_stride_45,D(c.num(c.get(c.val(v_data_44),S("length"))?)/c.num(D(8.0))));
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(8.0))]),c.func(v_callback_46,false,Some(this),&[v_stride_45,v_data_44])])?);
}
Ok(U)
}
// aj200pPatchDpi @ 174
fn v_aj200pPatchDpi_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_51=Cell::new(U);
let v_stage_52=Cell::new(U);
let v_patch_53=Cell::new(U);
store(&v_data_51,arg(args,0));
store(&v_stage_52,arg(args,1));
store(&v_patch_53,arg(args,2));
{
let v_current_54=Cell::new(U);
let v_next_55=Cell::new(U);
let v_stride_56=Cell::new(U);
let v_offset_57=Cell::new(U);
store(&v_current_54,c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pDecodeDpi")?,U,&[v_data_51.get()])?);
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[v_stage_52.get(),D(0.0),D(7.0),S("DPI stage")])?;
store(&v_next_55,c.method(v_data_51.get(),S("slice"),&[])?);
store(&v_stride_56,D(c.num(c.get(v_data_51.get(),S("length"))?)/c.num(D(8.0))));
store(&v_offset_57,D(c.num(v_stage_52.get())*c.num(v_stride_56.get())));
if c.truth({let left=B(!c.eq(c.get(v_patch_53.get(),S("x"))?,U));if !c.truth(left){B(!c.eq(c.get(v_patch_53.get(),S("y"))?,U))}else{left}}){{
let v_x_58=Cell::new(U);
let v_y_59=Cell::new(U);
store(&v_x_58,{let left=c.get(v_patch_53.get(),S("x"))?;if left.nil(){c.get(c.get(v_current_54.get(),v_stage_52.get())?,S("x"))?}else{left}});
store(&v_y_59,{let left=c.get(v_patch_53.get(),S("y"))?;if left.nil(){c.get(c.get(v_current_54.get(),v_stage_52.get())?,S("y"))?}else{left}});
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[v_x_58.get(),{if c.truth(B(c.eq(v_stride_56.get(),D(8.0)))){D(1.0)}else{D(50.0)}},{if c.truth(B(c.eq(v_stride_56.get(),D(8.0)))){D(80000.0)}else{D(51200.0)}},S("X DPI")])?;
let _=c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pInteger")?,U,&[v_y_59.get(),{if c.truth(B(c.eq(v_stride_56.get(),D(8.0)))){D(1.0)}else{D(50.0)}},{if c.truth(B(c.eq(v_stride_56.get(),D(8.0)))){D(80000.0)}else{D(51200.0)}},S("Y DPI")])?;
if c.truth(B(c.eq(v_stride_56.get(),D(6.0)))){{
let v_xc_60=Cell::new(U);
let v_yc_61=Cell::new(U);
if c.truth({let left=B(!c.eq(D(c.num(v_x_58.get())%c.num(D(50.0))),D(0.0)));if !c.truth(left){B(!c.eq(D(c.num(v_y_59.get())%c.num(D(50.0))),D(0.0)))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("This sensor uses 50-DPI steps.")])?);}
store(&v_xc_60,D(c.num(D(c.num(v_x_58.get())/c.num(D(50.0))))-c.num(D(1.0))));
store(&v_yc_61,D(c.num(D(c.num(v_y_59.get())/c.num(D(50.0))))-c.num(D(1.0))));
let _={let obj=v_next_55.get();let key=v_offset_57.get();c.set(obj,key,D((c.int(v_xc_60.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(1.0));c.set(obj,key,D((c.int(v_yc_61.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(2.0));c.set(obj,key,D((c.int(D((c.int(D((c.int(c.get(v_next_55.get(),c.add(v_offset_57.get(),D(2.0)))?)&c.int(D(51.0)))as f64))|c.int(D((c.int(D((c.int(v_xc_60.get())>>(c.int(D(8.0))&31))as f64))<<(c.int(D(6.0))&31))as f64)))as f64))|c.int(D((c.int(D((c.int(v_yc_61.get())>>(c.int(D(8.0))&31))as f64))<<(c.int(D(2.0))&31))as f64)))as f64))?};
}}else{{

let _={let obj=v_next_55.get();let key=v_offset_57.get();c.set(obj,key,D((c.int(D((c.int(D((c.int(v_y_59.get())>>(c.int(D(16.0))&31))as f64))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(v_x_58.get())>>(c.int(D(16.0))&31))as f64)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(1.0));c.set(obj,key,D((c.int(v_x_58.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(2.0));c.set(obj,key,D((c.int(D((c.int(v_x_58.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(3.0));c.set(obj,key,D((c.int(v_y_59.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_next_55.get();let key=c.add(v_offset_57.get(),D(4.0));c.set(obj,key,D((c.int(D((c.int(v_y_59.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}}
}}
if c.truth(B(!c.eq(c.get(v_patch_53.get(),S("color"))?,U))){let _=c.method(v_next_55.get(),S("set"),&[c.call(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"aj200pColorBytes")?,U,&[c.get(v_patch_53.get(),S("color"))?])?,D(c.num(c.add(v_offset_57.get(),v_stride_56.get()))-c.num(D(3.0)))])?;}
return Ok(v_next_55.get());
}
Ok(U)
}
// callback @ 208
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_63=caps[0];
let v___65=Cell::new(U);
let v_i_66=Cell::new(U);
store(&v___65,arg(args,0));
store(&v_i_66,arg(args,1));
Ok(c.list(&[c.get(c.val(v_data_63),D(c.num(v_i_66.get())*c.num(D(3.0))))?,c.get(c.val(v_data_63),c.add(D(c.num(v_i_66.get())*c.num(D(3.0))),D(1.0)))?,c.get(c.val(v_data_63),c.add(D(c.num(v_i_66.get())*c.num(D(3.0))),D(2.0)))?]))
}
// aj200pDecodeKeys @ 205
fn v_aj200pDecodeKeys_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_63=c.slot(U);
c.assign(v_data_63,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(c.val(v_data_63),S("length"))?,D(33.0)));if c.truth(left){B(!c.eq(c.get(c.val(v_data_63),S("length"))?,D(21.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Unsupported AJ200P key-map layout.")])?);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.get(c.val(v_data_63),S("length"))?)/c.num(D(3.0))))]),c.func(v_callback_64,false,Some(this),&[v_data_63])])?);
}
Ok(U)
}
// callback @ 325
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_label_68=caps[0];
let v_action_71=Cell::new(U);
store(&v_action_71,arg(args,0));
Ok(B(c.eq(c.get(v_action_71.get(),S("label"))?,c.val(v_label_68))))
}
// aj200pFindAction @ 324
fn v_aj200pFindAction_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_68=c.slot(U);
c.assign(v_label_68,arg(args,0));
{

return Ok({let left='v_opt_69: {c.get({let optional=c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_ACTIONS")?,S("find"),&[c.func(v_callback_70,false,Some(this),&[v_label_68])])?;if optional.nil(){break 'v_opt_69 U;}optional},S("binding"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 328
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_73=caps[0];
let v_byte_78=Cell::new(U);
let v_i_79=Cell::new(U);
store(&v_byte_78,arg(args,0));
store(&v_i_79,arg(args,1));
Ok(B(c.eq(v_byte_78.get(),c.get(c.val(v_binding_73),v_i_79.get())?)))
}
// callback @ 328
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_binding_73=caps[0];
let v_candidate_76=Cell::new(U);
store(&v_candidate_76,arg(args,0));
Ok(c.method(c.get(v_candidate_76.get(),S("binding"))?,S("every"),&[c.func(v_callback_77,false,Some(this),&[v_binding_73])])?)
}
// aj200pBindingLabel @ 327
fn v_aj200pBindingLabel_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_binding_73=c.slot(U);
c.assign(v_binding_73,arg(args,0));
{
let v_action_74=Cell::new(U);
store(&v_action_74,c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"AJ200P_ACTIONS")?,S("find"),&[c.func(v_callback_75,false,Some(this),&[v_binding_73])])?);
if c.truth(v_action_74.get()){return Ok(c.get(v_action_74.get(),S("label"))?);}
if c.truth(B(c.eq(c.get(c.val(v_binding_73),D(0.0))?,D(5.0)))){return Ok(S("Custom shortcut"));}
if c.truth(B(c.eq(c.get(c.val(v_binding_73),D(0.0))?,D(6.0)))){return Ok(c.concat(&[S("Macro "),c.add(c.get(c.val(v_binding_73),D(1.0))?,D(1.0)),S("")]));}
return Ok(c.concat(&[S("Custom ("),c.method(c.val(v_binding_73),S("join"),&[S(",")])?,S(")")]));
}
Ok(U)
}
// callback @ 211
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_81=Cell::new(U);
let v_type_82=Cell::new(U);
let v_arg1_83=Cell::new(U);
let v_arg2_84=Cell::new(U);
store(&v_label_81,arg(args,0));
store(&v_type_82,arg(args,1));
let v_v_85=arg(args,2);store(&v_arg1_83,if v_v_85.undef(){D(0.0)}else{v_v_85});
let v_v_86=arg(args,3);store(&v_arg2_84,if v_v_86.undef(){D(0.0)}else{v_v_86});
Ok(c.method(c.load("m_ajazz_aj200p",super::m_ajazz_aj200p::init,"actions")?,S("push"),&[c.obj(&[(S("label"),v_label_81.get()),
(S("binding"),c.list(&[v_type_82.get(),v_arg1_83.get(),v_arg2_84.get()]))])])?)
}
