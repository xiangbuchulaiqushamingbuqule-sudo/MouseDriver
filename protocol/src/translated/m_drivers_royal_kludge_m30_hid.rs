// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/royal-kludge/m30-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_royal_kludge_m30_hid","decodeM30WiredReply",c.func(v_decodeM30WiredReply_1,false,None,&[]));
c.define("m_drivers_royal_kludge_m30_hid","NAME",S("Royal Kludge M30"));
c.define("m_drivers_royal_kludge_m30_hid","WRITE_SETTINGS",D(4.0));
c.define("m_drivers_royal_kludge_m30_hid","WRITE_BUTTONS",D(1.0));
c.define("m_drivers_royal_kludge_m30_hid","SETTINGS_ARGUMENT",D(0.0));
c.define("m_drivers_royal_kludge_m30_hid","BUTTON_TABLE_LENGTH",D(80.0));
c.define("m_drivers_royal_kludge_m30_hid","M30_MAX_DPI",D(24000.0));
c.define("m_drivers_royal_kludge_m30_hid","BUTTON_NAMES",c.list(&[S("Left"),S("Right"),S("Middle"),S("Forward"),S("Back"),S("DPI")]));
c.define("m_drivers_royal_kludge_m30_hid","DEFAULT_BUTTON_TABLE",c.literal("[[1,1,1,0],[1,2,1,0],[1,3,1,0],[1,4,1,0],[1,5,1,0],[5,4,0,0]]")?);
c.define("m_drivers_royal_kludge_m30_hid","BUTTON_ACTIONS",c.list(&[c.obj(&[(S("label"),S("Left click")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(0.0))?)]),c.obj(&[(S("label"),S("Right click")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(1.0))?)]),c.obj(&[(S("label"),S("Middle click")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(2.0))?)]),c.obj(&[(S("label"),S("Back")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(4.0))?)]),c.obj(&[(S("label"),S("Forward")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(3.0))?)]),c.obj(&[(S("label"),S("DPI cycle")),
(S("code"),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(5.0))?)])]));
c.define("m_drivers_royal_kludge_m30_hid","codeKey",c.func(v_callback_10,false,Some(this),&[]));
c.define("m_drivers_royal_kludge_m30_hid","ACTION_BY_CODE",c.new_(c.global("Map"),&[c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?])?);
c.define("m_drivers_royal_kludge_m30_hid","delay",c.func(v_callback_18,false,Some(this),&[]));
c.define("m_drivers_royal_kludge_m30_hid","RoyalKludgeM30HidClient",{let class=c.class("RoyalKludgeM30HidClient",U,c.func(v_RoyalKludgeM30HidClient_fields_135,false,None,&[]),c.func(v_RoyalKludgeM30HidClient_constructor_22,false,None,&[]),&[(false,false,"getDpiOptions",c.func(v_RoyalKludgeM30HidClient_getDpiOptions_24,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RoyalKludgeM30HidClient_getSupportedPollingRates_28,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_RoyalKludgeM30HidClient_getButtonOptions_30,false,None,&[])),
(false,false,"getButtonMappings",c.func(v_RoyalKludgeM30HidClient_getButtonMappings_34,false,None,&[])),
(false,false,"getDefaultButtonMappings",c.func(v_RoyalKludgeM30HidClient_getDefaultButtonMappings_41,false,None,&[])),
(false,false,"setPollingRate",c.func(v_RoyalKludgeM30HidClient_setPollingRate_48,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_RoyalKludgeM30HidClient_setButtonMapping_55,false,None,&[])),
(false,false,"resetButtonMappings",c.func(v_RoyalKludgeM30HidClient_resetButtonMappings_69,false,None,&[])),
(false,false,"writeButtonTable",c.func(v_RoyalKludgeM30HidClient_writeButtonTable_75,true,None,&[])),
(false,false,"open",c.func(v_RoyalKludgeM30HidClient_open_80,true,None,&[])),
(false,false,"close",c.func(v_RoyalKludgeM30HidClient_close_81,true,None,&[])),
(false,false,"readStatus",c.func(v_RoyalKludgeM30HidClient_readStatus_83,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RoyalKludgeM30HidClient_setActiveDpiStage_96,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RoyalKludgeM30HidClient_setDpiStageValue_103,false,None,&[])),
(false,false,"setDpi",c.func(v_RoyalKludgeM30HidClient_setDpi_110,false,None,&[])),
(false,false,"readSettings",c.func(v_RoyalKludgeM30HidClient_readSettings_118,false,None,&[])),
(false,false,"read",c.func(v_RoyalKludgeM30HidClient_read_119,true,None,&[])),
(false,false,"update",c.func(v_RoyalKludgeM30HidClient_update_125,false,None,&[])),
(false,false,"run",c.func(v_RoyalKludgeM30HidClient_run_130,false,None,&[]))]);class});
Ok(U)
}
// decodeM30WiredReply @ 37
fn v_decodeM30WiredReply_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_2=Cell::new(U);
let v_command_3=Cell::new(U);
let v_argument_4=Cell::new(U);
let v_length_5=Cell::new(U);
store(&v_reply_2,arg(args,0));
store(&v_command_3,arg(args,1));
store(&v_argument_4,arg(args,2));
store(&v_length_5,arg(args,3));
{
let v_offsets_6=Cell::new(U);
store(&v_offsets_6,{if c.truth(B(c.eq(c.get(v_reply_2.get(),D(0.0))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?))){c.list(&[D(1.0),D(0.0)])}else{c.list(&[D(0.0)])}});
{'v_loop_7: for elem in c.items(v_offsets_6.get())?{c.step()?;let v_offset_8=Cell::new(U);store(&v_offset_8,elem);'v_loop_7_next: {{
let v_start_9=Cell::new(U);
store(&v_start_9,c.add(v_offset_8.get(),D(7.0)));
if c.truth({let left={let left={let left={let left={let left={let left=B(c.cmp(c.get(v_reply_2.get(),S("length"))?,c.add(v_start_9.get(),v_length_5.get()))>=0.0);if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(1.0)))?,v_command_3.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(2.0)))?,v_argument_4.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(3.0)))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(4.0)))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(5.0)))?,D((c.int(v_length_5.get())&c.int(D(255.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_2.get(),c.add(v_offset_8.get(),D(6.0)))?,D((c.int(v_length_5.get())>>(c.int(D(8.0))&31))as f64)))}else{left}}){{

return Ok(c.method(v_reply_2.get(),S("slice"),&[v_start_9.get(),c.add(v_start_9.get(),v_length_5.get())])?);
}}
}}}}
return Err(c.new_(c.global("Error"),&[S("Unexpected Royal Kludge M30 wired reply.")])?);
}
Ok(U)
}
// callback @ 28
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_13=Cell::new(U);
store(&v_byte_13,arg(args,0));
Ok(c.method(c.method(v_byte_13.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 28
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_11=Cell::new(U);
store(&v_code_11,arg(args,0));
Ok(c.method(c.method(v_code_11.get(),S("map"),&[c.func(v_callback_12,false,Some(this),&[])])?,S("join"),&[S("")])?)
}
// callback @ 29
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_15=Cell::new(U);
let v_code_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_label_15,c.get(v_v_17,S("label"))?);store(&v_code_16,c.get(v_v_17,S("code"))?);
Ok(c.list(&[c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"codeKey")?,U,&[v_code_16.get()])?,v_label_15.get()]))
}
// callback @ 30
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_19=caps[0];
let v_resolve_21=Cell::new(U);
store(&v_resolve_21,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_21.get(),c.val(v_ms_19)])?)
}
// callback @ 30
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_19=c.slot(U);
c.assign(v_ms_19,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_20,false,Some(this),&[v_ms_19])])?)
}
// RoyalKludgeM30HidClient_constructor @ 62
fn v_RoyalKludgeM30HidClient_constructor_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_23=Cell::new(U);
store(&v_device_23,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_23.get())?};
}
Ok(U)
}
// callback @ 66
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___26=Cell::new(U);
let v_index_27=Cell::new(U);
store(&v___26,arg(args,0));
store(&v_index_27,arg(args,1));
Ok(D(c.num(c.add(v_index_27.get(),D(1.0)))*c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))
}
// RoyalKludgeM30HidClient_getDpiOptions @ 65
fn v_RoyalKludgeM30HidClient_getDpiOptions_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?)/c.num(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)))]),c.func(v_callback_25,false,Some(this),&[])])?);
}
Ok(U)
}
// RoyalKludgeM30HidClient_getSupportedPollingRates @ 68
fn v_RoyalKludgeM30HidClient_getSupportedPollingRates_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_29=Vec::new();v_v_29.extend(c.items(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_POLLING_RATES")?)?);v_v_29}));
}
Ok(U)
}
// callback @ 72
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_32=Cell::new(U);
let v_v_33=arg(args,0);store(&v_label_32,c.get(v_v_33,S("label"))?);
Ok(v_label_32.get())
}
// RoyalKludgeM30HidClient_getButtonOptions @ 71
fn v_RoyalKludgeM30HidClient_getButtonOptions_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_31,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 77
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_40=Cell::new(U);
store(&v_byte_40,arg(args,0));
Ok(c.method(c.method(v_byte_40.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 75
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_36=Cell::new(U);
let v_slot_37=Cell::new(U);
store(&v_name_36,arg(args,0));
store(&v_slot_37,arg(args,1));
{
let v_code_38=Cell::new(U);
store(&v_code_38,c.get(c.get(this,S("buttonTable"))?,v_slot_37.get())?);
return Ok(c.list(&[v_name_36.get(),{let left=c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"ACTION_BY_CODE")?,S("get"),&[c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"codeKey")?,U,&[v_code_38.get()])?])?;if left.nil(){c.concat(&[S("Custom ("),c.method(c.method(v_code_38.get(),S("map"),&[c.func(v_callback_39,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S(")")])}else{left}}]));
}
Ok(U)
}
// RoyalKludgeM30HidClient_getButtonMappings @ 74
fn v_RoyalKludgeM30HidClient_getButtonMappings_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_NAMES")?,S("map"),&[c.func(v_callback_35,false,Some(this),&[])])?])?);
}
Ok(U)
}
// callback @ 83
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_47=Cell::new(U);
store(&v_byte_47,arg(args,0));
Ok(c.method(c.method(v_byte_47.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 81
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_43=Cell::new(U);
let v_slot_44=Cell::new(U);
store(&v_name_43,arg(args,0));
store(&v_slot_44,arg(args,1));
{
let v_code_45=Cell::new(U);
store(&v_code_45,c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,v_slot_44.get())?);
return Ok(c.list(&[v_name_43.get(),{let left=c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"ACTION_BY_CODE")?,S("get"),&[c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"codeKey")?,U,&[v_code_45.get()])?])?;if left.nil(){c.concat(&[S("Custom ("),c.method(c.method(v_code_45.get(),S("map"),&[c.func(v_callback_46,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S(")")])}else{left}}]));
}
Ok(U)
}
// RoyalKludgeM30HidClient_getDefaultButtonMappings @ 80
fn v_RoyalKludgeM30HidClient_getDefaultButtonMappings_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_NAMES")?,S("map"),&[c.func(v_callback_42,false,Some(this),&[])])?])?);
}
Ok(U)
}
// callback @ 91
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_50=caps[0];
let v_block_52=Cell::new(U);
store(&v_block_52,arg(args,0));
{

let _={let obj=v_block_52.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_block_52.get(),D(2.0))?)&c.int(D(240.0)))as f64))|c.int(c.val(v_code_50)))as f64))?};
}
Ok(U)
}
// callback @ 93
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_49=caps[0];
let v_actual_54=Cell::new(U);
store(&v_actual_54,arg(args,0));
Ok(B(c.eq(c.get(v_actual_54.get(),S("polling"))?,c.val(v_pollingRateHz_49))))
}
// RoyalKludgeM30HidClient_setPollingRate @ 86
fn v_RoyalKludgeM30HidClient_setPollingRate_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_49=c.slot(U);
c.assign(v_pollingRateHz_49,arg(args,0));
{
let v_code_50=c.slot(U);
c.assign(v_code_50,c.add(c.method(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_POLLING_RATES")?,S("indexOf"),&[c.val(v_pollingRateHz_49)])?,D(1.0)));
if c.truth(B(c.eq(c.val(v_code_50),D(0.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Royal Kludge M30 polling rate. Choose "),c.method(c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_POLLING_RATES")?,S("join"),&[S(", ")])?,S(" Hz.")])])?);
}}
return Ok(c.method(this,S("update"),&[c.func(v_callback_51,false,Some(this),&[v_code_50]),c.func(v_callback_53,false,Some(this),&[v_pollingRateHz_49])])?);
}
Ok(U)
}
// callback @ 106
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_57=caps[0];
let v_candidate_63=Cell::new(U);
store(&v_candidate_63,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_63.get(),S("label"))?,c.val(v_action_57))))
}
// callback @ 112
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_59=caps[0];
let v_selected_60=caps[1];
let v_code_65=Cell::new(U);
let v_index_66=Cell::new(U);
store(&v_code_65,arg(args,0));
store(&v_index_66,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_66.get(),c.val(v_slot_59)))){c.get(c.val(v_selected_60),S("code"))?}else{v_code_65.get()}})
}
// callback @ 113
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_68=Cell::new(U);
store(&v_code_68,arg(args,0));
Ok(B(c.eq(c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"codeKey")?,U,&[v_code_68.get()])?,c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"codeKey")?,U,&[c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,D(0.0))?])?)))
}
// callback @ 102
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_56=caps[0];
let v_action_57=caps[1];


{
let v_slot_59=c.slot(U);
let v_selected_60=c.slot(U);
let v_table_61=Cell::new(U);
c.assign(v_slot_59,c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_56)])?);
if c.truth(B(c.cmp(c.val(v_slot_59),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Royal Kludge M30 has no \""),c.val(v_button_56),S("\" button.")])])?);}
c.assign(v_selected_60,c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_ACTIONS")?,S("find"),&[c.func(v_callback_62,false,Some(this),&[v_action_57])])?);
if c.truth(B(!c.truth(c.val(v_selected_60)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("\""),c.val(v_action_57),S("\" is not a supported Royal Kludge M30 button action.")])])?);}
if c.truth(B(!c.truth(c.get(this,S("buttonTableKnown"))?))){{

return Err(c.new_(c.global("Error"),&[S("The M30 cannot report its current button map. Restore factory button mappings first, then make edits.")])?);
}}
store(&v_table_61,c.method(c.get(this,S("buttonTable"))?,S("map"),&[c.func(v_callback_64,false,Some(this),&[v_slot_59,v_selected_60])])?);
if c.truth(B(!c.truth(c.method(v_table_61.get(),S("some"),&[c.func(v_callback_67,false,Some(this),&[])])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click assigned to at least one button.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeButtonTable"),&[v_table_61.get()])?)?;
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,v_table_61.get())?};
}
Ok(U)
}
// RoyalKludgeM30HidClient_setButtonMapping @ 101
fn v_RoyalKludgeM30HidClient_setButtonMapping_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_56=c.slot(U);
let v_action_57=c.slot(U);
c.assign(v_button_56,arg(args,0));
c.assign(v_action_57,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_58,true,Some(this),&[v_button_56,v_action_57])])?);
}
Ok(U)
}
// callback @ 124
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_73=Cell::new(U);
store(&v_code_73,arg(args,0));
Ok(c.list(&{let mut v_v_74=Vec::new();v_v_74.extend(c.items(v_code_73.get())?);v_v_74}))
}
// callback @ 123
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_71=Cell::new(U);
store(&v_table_71,c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,S("map"),&[c.func(v_callback_72,false,Some(this),&[])])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeButtonTable"),&[v_table_71.get()])?)?;
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,v_table_71.get())?};
let _={let obj=this;let key=S("buttonTableKnown");c.set(obj,key,B(true))?};
}
Ok(U)
}
// RoyalKludgeM30HidClient_resetButtonMappings @ 122
fn v_RoyalKludgeM30HidClient_resetButtonMappings_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_70,true,Some(this),&[])])?);
}
Ok(U)
}
// RoyalKludgeM30HidClient_writeButtonTable @ 131
fn v_RoyalKludgeM30HidClient_writeButtonTable_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_76=Cell::new(U);
store(&v_table_76,arg(args,0));
{
let v_payload_77=Cell::new(U);
store(&v_payload_77,c.new_(c.global("Uint8Array"),&[c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_TABLE_LENGTH")?])?);
{let v_slot_79=Cell::new(U);store(&v_slot_79,D(0.0));'v_loop_78: while c.truth(B(c.cmp(v_slot_79.get(),c.get(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"BUTTON_NAMES")?,S("length"))?)<0.0)){c.step()?;'v_loop_78_next: {{

let _=c.method(v_payload_77.get(),S("set"),&[c.get(v_table_76.get(),v_slot_79.get())?,D(c.num(v_slot_79.get())*c.num(D(4.0)))])?;
}}let _={let old=v_slot_79.get();let new=c.add(old,D(1.0));store(&v_slot_79,new);new};}}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"WRITE_BUTTONS")?,c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"SETTINGS_ARGUMENT")?,c.get(v_payload_77.get(),S("length"))?,v_payload_77.get()])?])?)?;
}
Ok(U)
}
// RoyalKludgeM30HidClient_open @ 140
fn v_RoyalKludgeM30HidClient_open_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 145
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RoyalKludgeM30HidClient_close @ 144
fn v_RoyalKludgeM30HidClient_close_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_82,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 151
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_85=Cell::new(U);
let v_receiver_86=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_settings_85,Null);
{let v_attempt_88=Cell::new(U);store(&v_attempt_88,D(0.0));'v_loop_87: while c.truth({let left=B(c.cmp(v_attempt_88.get(),D(3.0))<0.0);if c.truth(left){B(c.eq(v_settings_85.get(),Null))}else{left}}){c.step()?;'v_loop_87_next: {{

{let result=match (||->Result<Flow,V>{{

let _={store(&v_settings_85,c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[c.wait(c.method(this,S("readSettings"),&[])?)?,c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?])?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

if c.truth(B(c.cmp(v_attempt_88.get(),D(2.0))<0.0)){let _=c.wait(c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"delay")?,U,&[D(100.0)])?)?;}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_87;},Flow::Continue=>{break 'v_loop_87_next;}}}
}}let _={let old=v_attempt_88.get();let new=c.add(old,D(1.0));store(&v_attempt_88,new);new};}}
store(&v_receiver_86,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_RECEIVER_ID")?)));
return Ok(c.obj(&[(S("brand"),S("Royal Kludge")),
(S("name"),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"NAME")?),
(S("ui"),{let v_obj_89=c.obj(&[]);c.set(v_obj_89,S("family"),S("royal-kludge-m30"))?;
c.set(v_obj_89,S("defaultDisplayName"),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"NAME")?)?;
c.set(v_obj_89,S("settingsReady"),B(!c.eq(v_settings_85.get(),Null)))?;
c.set(v_obj_89,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_89,S("hideProcessingCard"),B(true))?;
c.set(v_obj_89,S("hideSleepCard"),B(true))?;
c.set(v_obj_89,S("hideSignalCard"),B(true))?;
c.set(v_obj_89,S("hideSingleDpi"),B(true))?;
c.set(v_obj_89,S("statusNote"),S("The M30 cannot report its button assignments. Restore factory mappings before editing so OpenMouse can preserve the other buttons."))?;
c.copy(v_obj_89,{if c.truth(v_settings_85.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(v_settings_85.get(),S("x"))?,S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?),
(S("maxDpi"),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?),
(S("stepDpi"),c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_DPI_STEP")?)]))])}else{c.obj(&[(S("statusNote"),S("Wake the M30 and refresh to read its DPI settings."))])}})?;v_obj_89}),
(S("dpi"),{let left='v_opt_90: {c.get(c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_90 U;}optional},S("x"))?,c.get(v_settings_85.get(),S("active"))?)?};if left.nil(){D(0.0)}else{left}}),
(S("dpiY"),'v_opt_91: {c.get(c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_91 U;}optional},S("y"))?,c.get(v_settings_85.get(),S("active"))?)?}),
(S("dpiStages"),'v_opt_92: {c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_92 U;}optional},S("x"))?}),
(S("dpiStagesY"),'v_opt_93: {c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_93 U;}optional},S("y"))?}),
(S("activeDpiStage"),'v_opt_94: {c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_94 U;}optional},S("active"))?}),
(S("supportsSeparateDpiAxes"),B(false)),
(S("pollingRateHz"),{let left='v_opt_95: {c.get({let optional=v_settings_85.get();if optional.nil(){break 'v_opt_95 U;}optional},S("polling"))?};if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("activeProfile"),Null),
(S("buttonMappings"),c.method(this,S("getButtonMappings"),&[])?),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?),
(S("defaultButtonMappings"),c.method(this,S("getDefaultButtonMappings"),&[])?),
(S("connectionType"),{if c.truth(v_receiver_86.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_receiver_86.get()){S("2.4 GHz receiver")}else{S("USB cable")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// RoyalKludgeM30HidClient_readStatus @ 150
fn v_RoyalKludgeM30HidClient_readStatus_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 209
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_97=caps[0];
let v_block_99=Cell::new(U);
let v_current_100=Cell::new(U);
store(&v_block_99,arg(args,0));
store(&v_current_100,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_97)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_97),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_97),c.get(c.get(v_current_100.get(),S("x"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Invalid Royal Kludge M30 DPI stage.")])?);
}}
let _={let obj=v_block_99.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.add(c.val(v_stage_97),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(D((c.int(c.get(v_block_99.get(),D(3.0))?)&c.int(D(15.0)))as f64)))as f64))?};
}
Ok(U)
}
// callback @ 214
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_97=caps[0];
let v_actual_102=Cell::new(U);
store(&v_actual_102,arg(args,0));
Ok(B(c.eq(c.get(v_actual_102.get(),S("active"))?,c.val(v_stage_97))))
}
// RoyalKludgeM30HidClient_setActiveDpiStage @ 208
fn v_RoyalKludgeM30HidClient_setActiveDpiStage_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_97=c.slot(U);
c.assign(v_stage_97,arg(args,0));
{

return Ok(c.method(this,S("update"),&[c.func(v_callback_98,false,Some(this),&[v_stage_97]),c.func(v_callback_101,false,Some(this),&[v_stage_97])])?);
}
Ok(U)
}
// callback @ 217
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_104=caps[0];
let v_dpi_105=caps[1];
let v_block_107=Cell::new(U);
store(&v_block_107,arg(args,0));
Ok(c.call(c.load("m_aula_index",super::m_aula_index::init,"setSc380ProStageDpi")?,U,&[v_block_107.get(),c.val(v_stage_104),c.val(v_dpi_105),c.val(v_dpi_105),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?])?)
}
// callback @ 217
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_104=caps[0];
let v_dpi_105=caps[1];
let v_actual_109=Cell::new(U);
store(&v_actual_109,arg(args,0));
Ok({let left=B(c.eq(c.get(c.get(v_actual_109.get(),S("x"))?,c.val(v_stage_104))?,c.val(v_dpi_105)));if c.truth(left){B(c.eq(c.get(c.get(v_actual_109.get(),S("y"))?,c.val(v_stage_104))?,c.val(v_dpi_105)))}else{left}})
}
// RoyalKludgeM30HidClient_setDpiStageValue @ 216
fn v_RoyalKludgeM30HidClient_setDpiStageValue_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_104=c.slot(U);
let v_dpi_105=c.slot(U);
c.assign(v_stage_104,arg(args,0));
c.assign(v_dpi_105,arg(args,1));
{

return Ok(c.method(this,S("update"),&[c.func(v_callback_106,false,Some(this),&[v_stage_104,v_dpi_105]),c.func(v_callback_108,false,Some(this),&[v_stage_104,v_dpi_105])])?);
}
Ok(U)
}
// callback @ 221
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_112=caps[0];
let v_dpi_111=caps[1];
let v_block_114=Cell::new(U);
let v_current_115=Cell::new(U);
store(&v_block_114,arg(args,0));
store(&v_current_115,arg(args,1));
{

let _={c.assign(v_stage_112,c.get(v_current_115.get(),S("active"))?)};
let _=c.call(c.load("m_aula_index",super::m_aula_index::init,"setSc380ProStageDpi")?,U,&[v_block_114.get(),c.val(v_stage_112),c.val(v_dpi_111),c.val(v_dpi_111),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?])?;
}
Ok(U)
}
// callback @ 224
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_112=caps[0];
let v_dpi_111=caps[1];
let v_actual_117=Cell::new(U);
store(&v_actual_117,arg(args,0));
Ok({let left=B(c.eq(c.get(c.get(v_actual_117.get(),S("x"))?,c.val(v_stage_112))?,c.val(v_dpi_111)));if c.truth(left){B(c.eq(c.get(c.get(v_actual_117.get(),S("y"))?,c.val(v_stage_112))?,c.val(v_dpi_111)))}else{left}})
}
// RoyalKludgeM30HidClient_setDpi @ 219
fn v_RoyalKludgeM30HidClient_setDpi_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_111=c.slot(U);
c.assign(v_dpi_111,arg(args,0));
{
let v_stage_112=c.slot(U);
c.assign(v_stage_112,D(0.0));
return Ok(c.method(this,S("update"),&[c.func(v_callback_113,false,Some(this),&[v_stage_112,v_dpi_111]),c.func(v_callback_116,false,Some(this),&[v_stage_112,v_dpi_111])])?);
}
Ok(U)
}
// RoyalKludgeM30HidClient_readSettings @ 226
fn v_RoyalKludgeM30HidClient_readSettings_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("read"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_READ_SETTINGS")?,c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"SETTINGS_ARGUMENT")?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_SETTINGS_LENGTH")?])?);
}
Ok(U)
}
// RoyalKludgeM30HidClient_read @ 229
fn v_RoyalKludgeM30HidClient_read_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_120=Cell::new(U);
let v_argument_121=Cell::new(U);
let v_length_122=Cell::new(U);
store(&v_command_120,arg(args,0));
store(&v_argument_121,arg(args,1));
store(&v_length_122,arg(args,2));
{
let v_view_123=Cell::new(U);
let v_reply_124=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[v_command_120.get(),v_argument_121.get(),v_length_122.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"delay")?,U,&[D(30.0)])?)?;
store(&v_view_123,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?])?)?);
store(&v_reply_124,c.new_(c.global("Uint8Array"),&[c.get(v_view_123.get(),S("buffer"))?,c.get(v_view_123.get(),S("byteOffset"))?,c.get(v_view_123.get(),S("byteLength"))?])?);
return Ok({if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_RECEIVER_ID")?))){c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProReply")?,U,&[v_reply_124.get(),v_command_120.get(),v_argument_121.get(),v_length_122.get()])?}else{c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"decodeM30WiredReply")?,U,&[v_reply_124.get(),v_command_120.get(),v_argument_121.get(),v_length_122.get()])?}});
}
Ok(U)
}
// callback @ 239
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_edit_126=caps[0];
let v_verify_127=caps[1];


{
let v_block_129=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_block_129,c.wait(c.method(this,S("readSettings"),&[])?)?);
let _=c.call(c.val(v_edit_126),U,&[v_block_129.get(),c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[v_block_129.get(),c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?])?])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_aula_index",super::m_aula_index::init,"SC380_PRO_REPORT_ID")?,c.call(c.load("m_aula_index",super::m_aula_index::init,"encodeSc380ProReport")?,U,&[c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"WRITE_SETTINGS")?,c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"SETTINGS_ARGUMENT")?,c.get(v_block_129.get(),S("length"))?,v_block_129.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"delay")?,U,&[D(250.0)])?)?;
if c.truth(B(!c.truth(c.call(c.val(v_verify_127),U,&[c.call(c.load("m_aula_index",super::m_aula_index::init,"decodeSc380ProSettings")?,U,&[c.wait(c.method(this,S("readSettings"),&[])?)?,c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"M30_MAX_DPI")?])?])?))){{

return Err(c.new_(c.global("Error"),&[S("The Royal Kludge M30 did not keep the requested setting.")])?);
}}
}
Ok(U)
}
// RoyalKludgeM30HidClient_update @ 238
fn v_RoyalKludgeM30HidClient_update_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_edit_126=c.slot(U);
let v_verify_127=c.slot(U);
c.assign(v_edit_126,arg(args,0));
c.assign(v_verify_127,arg(args,1));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_128,true,Some(this),&[v_edit_126,v_verify_127])])?);
}
Ok(U)
}
// callback @ 252
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 252
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RoyalKludgeM30HidClient_run @ 250
fn v_RoyalKludgeM30HidClient_run_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_131=Cell::new(U);
store(&v_operation_131,arg(args,0));
{
let v_result_132=Cell::new(U);
store(&v_result_132,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_131.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_132.get(),S("then"),&[c.func(v_callback_133,false,Some(this),&[]),c.func(v_callback_134,false,Some(this),&[])])?)?};
return Ok(v_result_132.get());
}
Ok(U)
}
// callback @ 59
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_137=Cell::new(U);
store(&v_code_137,arg(args,0));
Ok(c.list(&{let mut v_v_138=Vec::new();v_v_138.extend(c.items(v_code_137.get())?);v_v_138}))
}
// RoyalKludgeM30HidClient_fields @ 0
fn v_RoyalKludgeM30HidClient_fields_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,c.method(c.load("m_drivers_royal_kludge_m30_hid",super::m_drivers_royal_kludge_m30_hid::init,"DEFAULT_BUTTON_TABLE")?,S("map"),&[c.func(v_callback_136,false,Some(this),&[])])?)?};
let _={let obj=this;let key=S("buttonTableKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
}
Ok(U)
}
