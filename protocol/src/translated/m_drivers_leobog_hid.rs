// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/leobog/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_leobog_hid","hasPowerReport",c.func(v_hasPowerReport_1,false,None,&[]));
c.define("m_drivers_leobog_hid","responseMatchesCommand",c.func(v_responseMatchesCommand_8,false,None,&[]));
c.define("m_drivers_leobog_hid","defaultButtonTable",c.func(v_defaultButtonTable_15,false,None,&[]));
c.define("m_drivers_leobog_hid","isLeftClick",c.func(v_isLeftClick_18,false,None,&[]));
c.define("m_drivers_leobog_hid","macroBindingLabel",c.func(v_macroBindingLabel_20,false,None,&[]));
c.define("m_drivers_leobog_hid","macroBindingFor",c.func(v_macroBindingFor_23,false,None,&[]));
c.define("m_drivers_leobog_hid","RESPONSE_DELAY_MS",D(50.0));
c.define("m_drivers_leobog_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_leobog_hid","CONFIG_CACHE_MS",D(500.0));
c.define("m_drivers_leobog_hid","WIRELESS_CONFIG_READ_DEADLINE_MS",D(600.0));
c.define("m_drivers_leobog_hid","WIRED_CONFIG_READ_DEADLINE_MS",D(2500.0));
c.define("m_drivers_leobog_hid","CONFIG_RETRY_BACKOFF_MS",D(1000.0));
c.define("m_drivers_leobog_hid","POLL_BACKOFF_MS",D(4000.0));
c.define("m_drivers_leobog_hid","POLL_CONFIG_READ_DEADLINE_MS",D(600.0));
c.define("m_drivers_leobog_hid","SLOW_POLL_MS",D(500.0));
c.define("m_drivers_leobog_hid","CONFIG_WRITE_DEADLINE_MS",D(2500.0));
c.define("m_drivers_leobog_hid","WRITE_GAP_MS",D(80.0));
c.define("m_drivers_leobog_hid","sleep",c.func(v_callback_27,false,Some(this),&[]));
c.define("m_drivers_leobog_hid","LeobogGm3HidClient",{let class=c.class("LeobogGm3HidClient",U,c.func(v_LeobogGm3HidClient_fields_249,false,None,&[]),c.func(v_LeobogGm3HidClient_constructor_31,false,None,&[]),&[(true,false,"isSupported",c.func(v_LeobogGm3HidClient_isSupported_33,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_LeobogGm3HidClient_getDpiOptions_35,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_LeobogGm3HidClient_getDebounceOptions_40,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_LeobogGm3HidClient_getSupportedPollingRates_41,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_LeobogGm3HidClient_getSleepOptions_43,false,None,&[])),
(false,false,"getButtonOptions",c.func(v_LeobogGm3HidClient_getButtonOptions_44,false,None,&[])),
(false,false,"getButtonMappings",c.func(v_LeobogGm3HidClient_getButtonMappings_51,false,None,&[])),
(false,false,"getDefaultButtonMappings",c.func(v_LeobogGm3HidClient_getDefaultButtonMappings_52,false,None,&[])),
(false,false,"labelsForTable",c.func(v_LeobogGm3HidClient_labelsForTable_53,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_LeobogGm3HidClient_setButtonMapping_59,true,None,&[])),
(false,false,"writeButtonTable",c.func(v_LeobogGm3HidClient_writeButtonTable_71,true,None,&[])),
(false,false,"resetButtonMappings",c.func(v_LeobogGm3HidClient_resetButtonMappings_74,true,None,&[])),
(false,false,"getMacros",c.func(v_LeobogGm3HidClient_getMacros_77,false,None,&[])),
(false,false,"setMacro",c.func(v_LeobogGm3HidClient_setMacro_84,true,None,&[])),
(false,false,"open",c.func(v_LeobogGm3HidClient_open_88,true,None,&[])),
(false,false,"close",c.func(v_LeobogGm3HidClient_close_89,true,None,&[])),
(false,false,"readStatus",c.func(v_LeobogGm3HidClient_readStatus_90,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_LeobogGm3HidClient_setDpiStageValue_111,true,None,&[])),
(false,false,"setDpi",c.func(v_LeobogGm3HidClient_setDpi_115,true,None,&[])),
(false,false,"writeStageValue",c.func(v_LeobogGm3HidClient_writeStageValue_125,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_LeobogGm3HidClient_setActiveDpiStage_132,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_LeobogGm3HidClient_setDpiStageCount_139,true,None,&[])),
(false,false,"setPollingRate",c.func(v_LeobogGm3HidClient_setPollingRate_146,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_LeobogGm3HidClient_setDebounceTime_153,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_LeobogGm3HidClient_setSleepTimeout_160,true,None,&[])),
(false,false,"ui",c.func(v_LeobogGm3HidClient_ui_168,false,None,&[])),
(false,false,"product",c.func(v_LeobogGm3HidClient_product_178,false,None,&[])),
(false,false,"readLink",c.func(v_LeobogGm3HidClient_readLink_179,true,None,&[])),
(false,false,"settingsForStatus",c.func(v_LeobogGm3HidClient_settingsForStatus_181,true,None,&[])),
(false,false,"resetDevice",c.func(v_LeobogGm3HidClient_resetDevice_188,true,None,&[])),
(false,false,"readOnboard",c.func(v_LeobogGm3HidClient_readOnboard_189,true,None,&[])),
(false,false,"writeOnboard",c.func(v_LeobogGm3HidClient_writeOnboard_197,true,None,&[])),
(false,false,"apply",c.func(v_LeobogGm3HidClient_apply_200,true,None,&[])),
(false,false,"tryBattery",c.func(v_LeobogGm3HidClient_tryBattery_210,true,None,&[])),
(false,false,"exchange",c.func(v_LeobogGm3HidClient_exchange_217,true,None,&[])),
(false,false,"run",c.func(v_LeobogGm3HidClient_run_243,true,None,&[])),
(false,false,"operationQueuedBehind",c.func(v_LeobogGm3HidClient_operationQueuedBehind_248,false,None,&[]))]);class});
Ok(U)
}
// callback @ 58
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_7=Cell::new(U);
store(&v_report_7,arg(args,0));
Ok(B(c.eq(c.get(v_report_7.get(),S("reportId"))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?)))
}
// hasPowerReport @ 56
fn v_hasPowerReport_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

{'v_loop_3: for elem in c.items(v_collections_2.get())?{c.step()?;let v_collection_4=Cell::new(U);store(&v_collection_4,elem);'v_loop_3_next: {{

if c.truth('v_opt_5: {{let recv=c.get(v_collection_4.get(),S("featureReports"))?;if recv.nil(){break 'v_opt_5 U;}c.method(recv,S("some"),&[c.func(v_callback_6,false,Some(this),&[])])?}}){{

return Ok(B(true));
}}
if c.truth(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"hasPowerReport")?,U,&[{let left=c.get(v_collection_4.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?){return Ok(B(true));}
}}}}
return Ok(B(false));
}
Ok(U)
}
// callback @ 79
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_10=caps[0];
let v_frame_14=Cell::new(U);
store(&v_frame_14,arg(args,0));
Ok({let left=B(c.cmp(c.get(v_frame_14.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_frame_14.get(),D(2.0))?,c.val(v_command_10)))}else{left}})
}
// responseMatchesCommand @ 72
fn v_responseMatchesCommand_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_9=Cell::new(U);
let v_command_10=c.slot(U);
store(&v_response_9,arg(args,0));
c.assign(v_command_10,arg(args,1));
{
let v_withReportId_11=Cell::new(U);
let v_frames_12=Cell::new(U);
store(&v_withReportId_11,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_response_9.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_withReportId_11.get();let key=D(0.0);c.set(obj,key,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?)?};
let _=c.method(v_withReportId_11.get(),S("set"),&[v_response_9.get(),D(1.0)])?;
store(&v_frames_12,{if c.truth(B(c.eq(c.get(v_response_9.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?))){c.list(&[v_response_9.get(),v_withReportId_11.get()])}else{c.list(&[v_withReportId_11.get()])}});
return Ok(c.method(v_frames_12.get(),S("some"),&[c.func(v_callback_13,false,Some(this),&[v_command_10])])?);
}
Ok(U)
}
// callback @ 83
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_17=Cell::new(U);
store(&v_name_17,arg(args,0));
Ok({let left=c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3FindButtonAction")?,U,&[c.get(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_DEFAULT_BUTTONS")?,v_name_17.get())?])?;if left.nil(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{left}})
}
// defaultButtonTable @ 82
fn v_defaultButtonTable_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_16,false,Some(this),&[])])?);
}
Ok(U)
}
// isLeftClick @ 88
fn v_isLeftClick_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_19=Cell::new(U);
store(&v_code_19,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_code_19.get(),D(0.0))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_code_19.get(),D(1.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_code_19.get(),D(2.0))?,D(1.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_code_19.get(),D(3.0))?,D(0.0)))}else{left}});
}
Ok(U)
}
// macroBindingLabel @ 91
fn v_macroBindingLabel_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_21=Cell::new(U);
store(&v_code_21,arg(args,0));
{
let v_slot_22=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_leobog_macros",super::m_leobog_macros::init,"leobogGm3IsMacroBinding")?,U,&[v_code_21.get()])?))){return Ok(Null);}
store(&v_slot_22,c.get(v_code_21.get(),D(3.0))?);
return Ok({if c.truth(B(c.cmp(v_slot_22.get(),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)<0.0)){c.concat(&[S("Macro "),c.add(v_slot_22.get(),D(1.0)),S("")])}else{Null}});
}
Ok(U)
}
// macroBindingFor @ 102
fn v_macroBindingFor_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_24=Cell::new(U);
store(&v_label_24,arg(args,0));
{
let v_match_25=Cell::new(U);
let v_slot_26=Cell::new(U);
store(&v_match_25,c.method(c.pattern("^Macro (\\d+)$",""),S("exec"),&[v_label_24.get()])?);
if c.truth(B(!c.truth(v_match_25.get()))){return Ok(Null);}
store(&v_slot_26,D(c.num(c.call(c.global("Number"),U,&[c.get(v_match_25.get(),D(1.0))?])?)-c.num(D(1.0))));
return Ok({if c.truth({let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_slot_26.get()])?;if c.truth(left){B(c.cmp(v_slot_26.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_slot_26.get(),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)<0.0)}else{left}}){c.call(c.load("m_leobog_macros",super::m_leobog_macros::init,"leobogGm3MacroBindingCode")?,U,&[v_slot_26.get()])?}else{Null}});
}
Ok(U)
}
// callback @ 66
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_28=caps[0];
let v_resolve_30=Cell::new(U);
store(&v_resolve_30,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_30.get(),c.val(v_ms_28)])?)
}
// callback @ 66
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_28=c.slot(U);
c.assign(v_ms_28,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_29,false,Some(this),&[v_ms_28])])?)
}
// LeobogGm3HidClient_constructor @ 177
fn v_LeobogGm3HidClient_constructor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_32=Cell::new(U);
store(&v_device_32,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_32.get())?};
}
Ok(U)
}
// LeobogGm3HidClient_isSupported @ 180
fn v_LeobogGm3HidClient_isSupported_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_34=Cell::new(U);
store(&v_device_34,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_34.get(),S("vendorId"))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_PRODUCTS")?,S("has"),&[c.get(v_device_34.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"hasPowerReport")?,U,&[c.get(v_device_34.get(),S("collections"))?])?);
}
Ok(U)
}
// callback @ 190
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___38=Cell::new(U);
let v_index_39=Cell::new(U);
store(&v___38,arg(args,0));
store(&v_index_39,arg(args,1));
Ok(c.add(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?,D(c.num(v_index_39.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?))))
}
// LeobogGm3HidClient_getDpiOptions @ 188
fn v_LeobogGm3HidClient_getDpiOptions_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_count_36=Cell::new(U);
store(&v_count_36,c.add(D(c.num(D(c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MAX")?)-c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?)))/c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?)),D(1.0)));
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_36.get())]),c.func(v_callback_37,false,Some(this),&[])])?);
}
Ok(U)
}
// LeobogGm3HidClient_getDebounceOptions @ 192
fn v_LeobogGm3HidClient_getDebounceOptions_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DEBOUNCE_OPTIONS")?);
}
Ok(U)
}
// LeobogGm3HidClient_getSupportedPollingRates @ 195
fn v_LeobogGm3HidClient_getSupportedPollingRates_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?)?);v_v_42}));
}
Ok(U)
}
// LeobogGm3HidClient_getSleepOptions @ 203
fn v_LeobogGm3HidClient_getSleepOptions_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(0.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0),D(900.0),D(1200.0)]));
}
Ok(U)
}
// callback @ 209
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_47=Cell::new(U);
store(&v_action_47,arg(args,0));
Ok(c.get(v_action_47.get(),S("label"))?)
}
// callback @ 210
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___49=Cell::new(U);
let v_slot_50=Cell::new(U);
store(&v___49,arg(args,0));
store(&v_slot_50,arg(args,1));
Ok(c.concat(&[S("Macro "),c.add(v_slot_50.get(),D(1.0)),S("")]))
}
// LeobogGm3HidClient_getButtonOptions @ 207
fn v_LeobogGm3HidClient_getButtonOptions_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_45=Vec::new();v_v_45.extend(c.items(c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_46,false,Some(this),&[])])?)?);v_v_45.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)]),c.func(v_callback_48,false,Some(this),&[])])?)?);v_v_45}));
}
Ok(U)
}
// LeobogGm3HidClient_getButtonMappings @ 218
fn v_LeobogGm3HidClient_getButtonMappings_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("labelsForTable"),&[c.get(this,S("buttonTable"))?])?);
}
Ok(U)
}
// LeobogGm3HidClient_getDefaultButtonMappings @ 222
fn v_LeobogGm3HidClient_getDefaultButtonMappings_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("labelsForTable"),&[c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"defaultButtonTable")?,U,&[])?])?);
}
Ok(U)
}
// callback @ 226
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_54=caps[0];
let v_name_56=Cell::new(U);
let v_slot_57=Cell::new(U);
store(&v_name_56,arg(args,0));
store(&v_slot_57,arg(args,1));
{
let v_code_58=Cell::new(U);
store(&v_code_58,{let left=c.get(c.val(v_table_54),v_slot_57.get())?;if left.nil(){c.list(&[D(0.0),D(0.0),D(0.0),D(0.0)])}else{left}});
return Ok(c.list(&[v_name_56.get(),{let left={let left=c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3ButtonLabel")?,U,&[v_code_58.get()])?;if left.nil(){c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"macroBindingLabel")?,U,&[v_code_58.get()])?}else{left}};if left.nil(){c.concat(&[S("Custom ("),c.method(v_code_58.get(),S("join"),&[S(", ")])?,S(")")])}else{left}}]));
}
Ok(U)
}
// LeobogGm3HidClient_labelsForTable @ 225
fn v_LeobogGm3HidClient_labelsForTable_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_54=c.slot(U);
c.assign(v_table_54,arg(args,0));
{

return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_NAMES")?,S("map"),&[c.func(v_callback_55,false,Some(this),&[v_table_54])])?])?);
}
Ok(U)
}
// callback @ 252
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_65=caps[0];
let v_code_66=caps[1];
let v_entry_69=Cell::new(U);
let v_index_70=Cell::new(U);
store(&v_entry_69,arg(args,0));
store(&v_index_70,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_70.get(),c.val(v_slot_65)))){c.val(v_code_66)}else{v_entry_69.get()}})
}
// callback @ 240
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_60=caps[0];
let v_actionLabel_61=caps[1];
let v_options_62=caps[2];


{
let v_slot_65=c.slot(U);
let v_code_66=c.slot(U);
let v_table_67=Cell::new(U);
c.assign(v_slot_65,c.method(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_NAMES")?,S("indexOf"),&[c.val(v_button_60)])?);
if c.truth(B(c.cmp(c.val(v_slot_65),D(0.0))<0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.val(v_button_60),S("\" button.")])])?);
}}
c.assign(v_code_66,{let left=c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3FindButtonAction")?,U,&[c.val(v_actionLabel_61)])?;if left.nil(){c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"macroBindingFor")?,U,&[c.val(v_actionLabel_61)])?}else{left}});
if c.truth(B(c.eq(c.val(v_code_66),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("\""),c.val(v_actionLabel_61),S("\" is not one of the GM3 button actions.")])])?);
}}
if c.truth({let left=B(!c.truth(c.get(this,S("buttonTableKnown"))?));if c.truth(left){B(!c.eq(c.get(c.val(v_options_62),S("overwriteUnknownBindings"))?,B(true)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The button list contains factory defaults, not the mouse's bindings. Confirm replacing all unknown bindings with overwriteUnknownBindings: true, or explicitly reset the button mappings first.")])?);
}}
store(&v_table_67,c.method(c.get(this,S("buttonTable"))?,S("map"),&[c.func(v_callback_68,false,Some(this),&[v_slot_65,v_code_66])])?);
if c.truth({let left=c.method(c.get(this,S("buttonTable"))?,S("some"),&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"isLeftClick")?])?;if c.truth(left){B(!c.truth(c.method(v_table_67.get(),S("some"),&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"isLeftClick")?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeButtonTable"),&[c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3EncodeButtonTable")?,U,&[v_table_67.get()])?])?)?;
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,v_table_67.get())?};
let _={let obj=this;let key=S("buttonTableKnown");c.set(obj,key,B(true))?};
}
Ok(U)
}
// LeobogGm3HidClient_setButtonMapping @ 239
fn v_LeobogGm3HidClient_setButtonMapping_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_60=c.slot(U);
let v_actionLabel_61=c.slot(U);
let v_options_62=c.slot(U);
c.assign(v_button_60,arg(args,0));
c.assign(v_actionLabel_61,arg(args,1));
let v_v_63=arg(args,2);c.assign(v_options_62,if v_v_63.undef(){c.obj(&[])}else{v_v_63});
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_64,true,Some(this),&[v_button_60,v_actionLabel_61,v_options_62])])?)?);
}
Ok(U)
}
// LeobogGm3HidClient_writeButtonTable @ 263
fn v_LeobogGm3HidClient_writeButtonTable_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_72=Cell::new(U);
store(&v_payload_72,arg(args,0));
{
let v_request_73=Cell::new(U);
store(&v_request_73,c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildButtonRequest")?,U,&[v_payload_72.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?,c.get(c.method(v_request_73.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 274
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_76=Cell::new(U);
store(&v_table_76,c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"defaultButtonTable")?,U,&[])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeButtonTable"),&[c.call(c.load("m_leobog_buttons",super::m_leobog_buttons::init,"leobogGm3EncodeButtonTable")?,U,&[v_table_76.get()])?])?)?;
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,v_table_76.get())?};
let _={let obj=this;let key=S("buttonTableKnown");c.set(obj,key,B(true))?};
}
Ok(U)
}
// LeobogGm3HidClient_resetButtonMappings @ 273
fn v_LeobogGm3HidClient_resetButtonMappings_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_75,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 286
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_step_81=Cell::new(U);
store(&v_step_81,arg(args,0));
Ok({let v_obj_82=c.obj(&[]);c.copy(v_obj_82,v_step_81.get())?;
c.set(v_obj_82,S("event"),{let v_obj_83=c.obj(&[]);c.copy(v_obj_83,c.get(v_step_81.get(),S("event"))?)?;v_obj_83})?;v_obj_82})
}
// callback @ 284
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_79=Cell::new(U);
store(&v_macro_79,arg(args,0));
Ok({if c.truth(B(c.eq(v_macro_79.get(),Null))){Null}else{c.obj(&[(S("name"),c.get(v_macro_79.get(),S("name"))?),
(S("steps"),c.method(c.get(v_macro_79.get(),S("steps"))?,S("map"),&[c.func(v_callback_80,false,Some(this),&[])])?)])}})
}
// LeobogGm3HidClient_getMacros @ 283
fn v_LeobogGm3HidClient_getMacros_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.get(this,S("macros"))?,S("map"),&[c.func(v_callback_78,false,Some(this),&[])])?);
}
Ok(U)
}
// LeobogGm3HidClient_setMacro @ 290
fn v_LeobogGm3HidClient_setMacro_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_85=Cell::new(U);
let v__name_86=Cell::new(U);
let v__steps_87=Cell::new(U);
store(&v_slot_85,arg(args,0));
store(&v__name_86,arg(args,1));
store(&v__steps_87,arg(args,2));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_85.get()])?));if !c.truth(left){B(c.cmp(v_slot_85.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_85.get(),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The GM3 has "),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?,S(" macro slots.")])])?);
}}
return Err(c.new_(c.global("Error"),&[S("GM3 macro uploads are unavailable: the captured record has no verified slot selector. Use the vendor application to upload macros.")])?);
}
Ok(U)
}
// LeobogGm3HidClient_open @ 296
fn v_LeobogGm3HidClient_open_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// LeobogGm3HidClient_close @ 300
fn v_LeobogGm3HidClient_close_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 306
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_startedAt_91=caps[0];


{
let v_product_93=Cell::new(U);
let v_linked_94=Cell::new(U);
let v_name_95=Cell::new(U);
let v_abandoned_96=Cell::new(U);
let v_settings_97=Cell::new(U);
let v_config_98=Cell::new(U);
let v_queried_99=Cell::new(U);
let v_percent_100=Cell::new(U);
let v_status_101=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth({let left=B(!c.eq(c.get(this,S("lastStatus"))?,Null));if c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("pollRetryAfter"))?)<0.0)}else{left}}){{
let v_replayed_102=Cell::new(U);
store(&v_replayed_102,{let v_obj_103=c.obj(&[]);c.copy(v_obj_103,c.get(this,S("lastStatus"))?)?;v_obj_103});
let _={let obj=v_replayed_102.get();let key=S("buttonMappings");c.set(obj,key,c.method(this,S("getButtonMappings"),&[])?)?};
let _={let obj=v_replayed_102.get();let key=S("buttonOptions");c.set(obj,key,c.method(this,S("getButtonOptions"),&[])?)?};
let _={let obj=v_replayed_102.get();let key=S("defaultButtonMappings");c.set(obj,key,c.method(this,S("getDefaultButtonMappings"),&[])?)?};
let _={let obj=v_replayed_102.get();let key=S("leobogMacros");c.set(obj,key,c.method(this,S("getMacros"),&[])?)?};
if c.truth(B(!c.eq(c.get(this,S("configCache"))?,Null))){{
let v_cached_104=Cell::new(U);
store(&v_cached_104,c.get(c.get(this,S("configCache"))?,S("config"))?);
let _={let obj=v_replayed_102.get();let key=S("dpi");c.set(obj,key,c.get(c.get(v_cached_104.get(),S("dpiStages"))?,c.get(v_cached_104.get(),S("activeStage"))?)?)?};
let _={let obj=v_replayed_102.get();let key=S("dpiStages");c.set(obj,key,c.method(c.get(v_cached_104.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(v_cached_104.get(),S("stageCount"))?])?)?};
let _={let obj=v_replayed_102.get();let key=S("activeDpiStage");c.set(obj,key,c.get(v_cached_104.get(),S("activeStage"))?)?};
let _={let obj=v_replayed_102.get();let key=S("pollingRateHz");c.set(obj,key,c.get(v_cached_104.get(),S("pollingRateHz"))?)?};
let _={let obj=v_replayed_102.get();let key=S("debounceMs");c.set(obj,key,c.get(v_cached_104.get(),S("debounceMs"))?)?};
let _={let obj=v_replayed_102.get();let key=S("sleepTimeout");c.set(obj,key,D(c.num(c.get(v_cached_104.get(),S("sleepMinutes"))?)*c.num(D(60.0))))?};
let _={let obj=v_replayed_102.get();let key=S("ui");c.set(obj,key,c.method(this,S("ui"),&[c.method(this,S("product"),&[])?,c.get(c.get(this,S("lastStatusFlags"))?,S("linked"))?,v_cached_104.get(),c.get(c.get(this,S("lastStatusFlags"))?,S("refreshFailed"))?,{let left=c.get(v_replayed_102.get(),S("batteryPercent"))?;if left.nil(){Null}else{left}}])?)?};
}}
return Ok(v_replayed_102.get());
}}
store(&v_product_93,c.method(this,S("product"),&[])?);
store(&v_linked_94,{if c.truth(B(c.eq(c.get(v_product_93.get(),S("connection"))?,S("Wireless")))){c.wait(c.method(this,S("readLink"),&[])?)?}else{Null}});
store(&v_name_95,c.concat(&[S("LEOBOG "),c.get(v_product_93.get(),S("name"))?,S("")]));
store(&v_abandoned_96,c.get(this,S("abandonedReceive"))?);
store(&v_settings_97,{if c.truth({let left=B(c.eq(v_linked_94.get(),B(false)));if !c.truth(left){v_abandoned_96.get()}else{left}}){c.obj(&[(S("config"),{let left='v_opt_105: {c.get({let optional=c.get(this,S("configCache"))?;if optional.nil(){break 'v_opt_105 U;}optional},S("config"))?};if left.nil(){Null}else{left}}),
(S("refreshFailed"),v_abandoned_96.get())])}else{c.wait(c.method(this,S("settingsForStatus"),&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"POLL_CONFIG_READ_DEADLINE_MS")?])?)?}});
store(&v_config_98,c.get(v_settings_97.get(),S("config"))?);
store(&v_queried_99,{if c.truth({let left={let left=B(c.eq(c.get(v_product_93.get(),S("connection"))?,S("Wireless")));if c.truth(left){B(!c.truth(v_abandoned_96.get()))}else{left}};if c.truth(left){B(!c.truth(c.method(this,S("operationQueuedBehind"),&[])?))}else{left}}){c.wait(c.method(this,S("tryBattery"),&[])?)?}else{Null}});
store(&v_percent_100,{if c.truth(B(c.eq(c.get(v_product_93.get(),S("connection"))?,S("Wireless")))){{let left={let left=v_queried_99.get();if left.nil(){'v_opt_106: {c.get({let optional=v_config_98.get();if optional.nil(){break 'v_opt_106 U;}optional},S("reportedBatteryPercent"))?}}else{left}};if left.nil(){Null}else{left}}}else{Null}});
store(&v_status_101,c.obj(&[(S("brand"),S("LEOBOG")),
(S("name"),v_name_95.get()),
(S("ui"),c.method(this,S("ui"),&[v_product_93.get(),v_linked_94.get(),v_config_98.get(),c.get(v_settings_97.get(),S("refreshFailed"))?,v_percent_100.get()])?),
(S("batteryPercent"),v_percent_100.get()),
(S("batteryState"),{if c.truth(B(c.eq(c.get(v_product_93.get(),S("connection"))?,S("Wireless")))){S("Discharging")}else{S("Charging")}}),
(S("dpi"),{if c.truth(v_config_98.get()){c.get(c.get(v_config_98.get(),S("dpiStages"))?,c.get(v_config_98.get(),S("activeStage"))?)?}else{D(0.0)}}),
(S("dpiStages"),{if c.truth(v_config_98.get()){c.method(c.get(v_config_98.get(),S("dpiStages"))?,S("slice"),&[D(0.0),c.get(v_config_98.get(),S("stageCount"))?])?}else{U}}),
(S("activeDpiStage"),'v_opt_107: {c.get({let optional=v_config_98.get();if optional.nil(){break 'v_opt_107 U;}optional},S("activeStage"))?}),
(S("pollingRateHz"),{let left='v_opt_108: {c.get({let optional=v_config_98.get();if optional.nil(){break 'v_opt_108 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_109=Vec::new();v_v_109.extend(c.items(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?)?);v_v_109})),
(S("debounceMs"),{let left='v_opt_110: {c.get({let optional=v_config_98.get();if optional.nil(){break 'v_opt_110 U;}optional},S("debounceMs"))?};if left.nil(){Null}else{left}}),
(S("sleepTimeout"),{if c.truth(v_config_98.get()){D(c.num(c.get(v_config_98.get(),S("sleepMinutes"))?)*c.num(D(60.0)))}else{Null}}),
(S("buttonMappings"),c.method(this,S("getButtonMappings"),&[])?),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?),
(S("defaultButtonMappings"),c.method(this,S("getDefaultButtonMappings"),&[])?),
(S("leobogMacros"),c.method(this,S("getMacros"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),c.get(v_product_93.get(),S("connection"))?),
(S("connectionDetail"),{if c.truth(B(c.eq(c.get(v_product_93.get(),S("connection"))?,S("Wireless")))){S("2.4 GHz receiver")}else{S("USB cable")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
if c.truth(c.get(this,S("abandonedReceive"))?){{

let _={let obj=this;let key=S("abandonedReceive");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("pollRetryAfter");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"POLL_BACKOFF_MS")?))?};
}}
let _={let obj=this;let key=S("lastStatusFlags");c.set(obj,key,c.obj(&[(S("linked"),v_linked_94.get()),
(S("refreshFailed"),c.get(v_settings_97.get(),S("refreshFailed"))?)]))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,v_status_101.get())?};
if c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.val(v_startedAt_91))),c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"SLOW_POLL_MS")?)>0.0)){{

let _={let obj=this;let key=S("pollRetryAfter");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"POLL_BACKOFF_MS")?))?};
}}
return Ok(v_status_101.get());
}
Ok(U)
}
// LeobogGm3HidClient_readStatus @ 304
fn v_LeobogGm3HidClient_readStatus_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_startedAt_91=c.slot(U);
c.assign(v_startedAt_91,c.method(c.global("Date"),S("now"),&[])?);
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_92,true,Some(this),&[v_startedAt_91])])?)?);
}
Ok(U)
}
// callback @ 414
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_112=caps[0];
let v_dpi_113=caps[1];


{

let _=c.wait(c.method(this,S("writeStageValue"),&[c.val(v_stage_112),c.val(v_dpi_113)])?)?;
return Ok(c.val(v_dpi_113));
}
Ok(U)
}
// LeobogGm3HidClient_setDpiStageValue @ 413
fn v_LeobogGm3HidClient_setDpiStageValue_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_112=c.slot(U);
let v_dpi_113=c.slot(U);
c.assign(v_stage_112,arg(args,0));
c.assign(v_dpi_113,arg(args,1));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_114,true,Some(this),&[v_stage_112,v_dpi_113])])?)?);
}
Ok(U)
}
// callback @ 433
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_118=caps[0];
let v_dpi_116=caps[1];
let v_block_120=Cell::new(U);
store(&v_block_120,arg(args,0));
{
let v_config_121=Cell::new(U);
store(&v_config_121,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3DecodeOnboard")?,U,&[v_block_120.get()])?);
if c.truth(B(c.eq(v_config_121.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("Could not read the GM3 configuration block to find the active DPI stage.")])?);
}}
let _={c.assign(v_stage_118,c.get(v_config_121.get(),S("activeStage"))?)};
return Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithDpiStage")?,U,&[v_block_120.get(),c.val(v_stage_118),c.val(v_dpi_116)])?);
}
Ok(U)
}
// callback @ 440
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_118=caps[0];
let v_dpi_116=caps[1];
let v_config_123=Cell::new(U);
store(&v_config_123,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_config_123.get(),S("dpiStages"))?,c.val(v_stage_118))?,c.val(v_dpi_116))))
}
// callback @ 440
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_116=caps[0];
let v_stage_118=caps[1];


Ok(c.concat(&[S("The mouse did not keep "),c.val(v_dpi_116),S(" DPI on stage "),c.add(c.val(v_stage_118),D(1.0)),S(".")]))
}
// callback @ 431
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_116=caps[0];


{
let v_stage_118=c.slot(U);
c.assign(v_stage_118,D(0.0));
let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_119,false,Some(this),&[v_stage_118,v_dpi_116]),c.func(v_callback_122,false,Some(this),&[v_stage_118,v_dpi_116]),c.func(v_callback_124,false,Some(this),&[v_dpi_116,v_stage_118])])?)?;
return Ok(c.val(v_dpi_116));
}
Ok(U)
}
// LeobogGm3HidClient_setDpi @ 427
fn v_LeobogGm3HidClient_setDpi_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_116=c.slot(U);
c.assign(v_dpi_116,arg(args,0));
{

if c.truth(B(!c.truth(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3IsDpiValue")?,U,&[c.val(v_dpi_116)])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse supports "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?,S("-"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MAX")?,S(" DPI in steps of "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_117,true,Some(this),&[v_dpi_116])])?)?);
}
Ok(U)
}
// callback @ 448
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_126=caps[0];
let v_dpi_127=caps[1];
let v_block_129=Cell::new(U);
store(&v_block_129,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithDpiStage")?,U,&[v_block_129.get(),c.val(v_stage_126),c.val(v_dpi_127)])?)
}
// callback @ 448
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_126=caps[0];
let v_dpi_127=caps[1];
let v_config_131=Cell::new(U);
store(&v_config_131,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_config_131.get(),S("dpiStages"))?,c.val(v_stage_126))?,c.val(v_dpi_127))))
}
// LeobogGm3HidClient_writeStageValue @ 444
fn v_LeobogGm3HidClient_writeStageValue_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_126=c.slot(U);
let v_dpi_127=c.slot(U);
c.assign(v_stage_126,arg(args,0));
c.assign(v_dpi_127,arg(args,1));
{

if c.truth(B(!c.truth(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3IsDpiValue")?,U,&[c.val(v_dpi_127)])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse supports "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?,S("-"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MAX")?,S(" DPI in steps of "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_128,false,Some(this),&[v_stage_126,v_dpi_127]),c.func(v_callback_130,false,Some(this),&[v_stage_126,v_dpi_127]),c.concat(&[S("The mouse did not keep "),c.val(v_dpi_127),S(" DPI on stage "),c.add(c.val(v_stage_126),D(1.0)),S(".")])])?)?;
}
Ok(U)
}
// callback @ 452
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_133=caps[0];
let v_block_136=Cell::new(U);
store(&v_block_136,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithActiveStage")?,U,&[v_block_136.get(),c.val(v_stage_133)])?)
}
// callback @ 452
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_133=caps[0];
let v_config_138=Cell::new(U);
store(&v_config_138,arg(args,0));
Ok(B(c.eq(c.get(v_config_138.get(),S("activeStage"))?,c.val(v_stage_133))))
}
// callback @ 451
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_133=caps[0];


{

let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_135,false,Some(this),&[v_stage_133]),c.func(v_callback_137,false,Some(this),&[v_stage_133]),c.concat(&[S("The mouse did not switch to DPI stage "),c.add(c.val(v_stage_133),D(1.0)),S(".")])])?)?;
return Ok(c.val(v_stage_133));
}
Ok(U)
}
// LeobogGm3HidClient_setActiveDpiStage @ 450
fn v_LeobogGm3HidClient_setActiveDpiStage_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_133=c.slot(U);
c.assign(v_stage_133,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_134,true,Some(this),&[v_stage_133])])?)?);
}
Ok(U)
}
// callback @ 458
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_140=caps[0];
let v_block_143=Cell::new(U);
store(&v_block_143,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithStageCount")?,U,&[v_block_143.get(),c.val(v_count_140)])?)
}
// callback @ 458
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_140=caps[0];
let v_config_145=Cell::new(U);
store(&v_config_145,arg(args,0));
Ok(B(c.eq(c.get(v_config_145.get(),S("stageCount"))?,c.val(v_count_140))))
}
// callback @ 457
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_140=caps[0];


{

let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_142,false,Some(this),&[v_count_140]),c.func(v_callback_144,false,Some(this),&[v_count_140]),c.concat(&[S("The mouse did not keep "),c.val(v_count_140),S(" DPI stages.")])])?)?;
return Ok(c.val(v_count_140));
}
Ok(U)
}
// LeobogGm3HidClient_setDpiStageCount @ 456
fn v_LeobogGm3HidClient_setDpiStageCount_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_140=c.slot(U);
c.assign(v_count_140,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_141,true,Some(this),&[v_count_140])])?)?);
}
Ok(U)
}
// callback @ 464
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_147=caps[0];
let v_block_150=Cell::new(U);
store(&v_block_150,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithPollingRate")?,U,&[v_block_150.get(),c.val(v_hz_147)])?)
}
// callback @ 464
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_147=caps[0];
let v_config_152=Cell::new(U);
store(&v_config_152,arg(args,0));
Ok(B(c.eq(c.get(v_config_152.get(),S("pollingRateHz"))?,c.val(v_hz_147))))
}
// callback @ 463
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_147=caps[0];


{

let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_149,false,Some(this),&[v_hz_147]),c.func(v_callback_151,false,Some(this),&[v_hz_147]),c.concat(&[S("The mouse did not keep "),c.val(v_hz_147),S(" Hz.")])])?)?;
return Ok(c.val(v_hz_147));
}
Ok(U)
}
// LeobogGm3HidClient_setPollingRate @ 462
fn v_LeobogGm3HidClient_setPollingRate_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_147=c.slot(U);
c.assign(v_hz_147,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_148,true,Some(this),&[v_hz_147])])?)?);
}
Ok(U)
}
// callback @ 470
fn v_callback_156(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_154=caps[0];
let v_block_157=Cell::new(U);
store(&v_block_157,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithDebounce")?,U,&[v_block_157.get(),c.val(v_ms_154)])?)
}
// callback @ 470
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_154=caps[0];
let v_config_159=Cell::new(U);
store(&v_config_159,arg(args,0));
Ok(B(c.eq(c.get(v_config_159.get(),S("debounceMs"))?,c.val(v_ms_154))))
}
// callback @ 469
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_154=caps[0];


{

let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_156,false,Some(this),&[v_ms_154]),c.func(v_callback_158,false,Some(this),&[v_ms_154]),c.concat(&[S("The mouse did not keep "),c.val(v_ms_154),S(" ms debounce.")])])?)?;
return Ok(c.val(v_ms_154));
}
Ok(U)
}
// LeobogGm3HidClient_setDebounceTime @ 468
fn v_LeobogGm3HidClient_setDebounceTime_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_154=c.slot(U);
c.assign(v_ms_154,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_155,true,Some(this),&[v_ms_154])])?)?);
}
Ok(U)
}
// callback @ 481
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_162=caps[0];
let v_block_165=Cell::new(U);
store(&v_block_165,arg(args,0));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3WithSleepMinutes")?,U,&[v_block_165.get(),c.val(v_minutes_162)])?)
}
// callback @ 481
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_162=caps[0];
let v_config_167=Cell::new(U);
store(&v_config_167,arg(args,0));
Ok(B(c.eq(c.get(v_config_167.get(),S("sleepMinutes"))?,c.val(v_minutes_162))))
}
// callback @ 480
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_minutes_162=caps[0];
let v_seconds_161=caps[1];


{

let _=c.wait(c.method(this,S("apply"),&[c.func(v_callback_164,false,Some(this),&[v_minutes_162]),c.func(v_callback_166,false,Some(this),&[v_minutes_162]),c.concat(&[S("The mouse did not keep a "),{let left=c.val(v_minutes_162);if !c.truth(left){S("no")}else{left}},S(" minute auto-sleep timer.")])])?)?;
return Ok(c.val(v_seconds_161));
}
Ok(U)
}
// LeobogGm3HidClient_setSleepTimeout @ 475
fn v_LeobogGm3HidClient_setSleepTimeout_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_161=c.slot(U);
c.assign(v_seconds_161,arg(args,0));
{
let v_minutes_162=c.slot(U);
c.assign(v_minutes_162,D(c.num(c.val(v_seconds_161))/c.num(D(60.0))));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_minutes_162)])?));if !c.truth(left){B(c.cmp(c.val(v_minutes_162),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_minutes_162),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Auto-sleep must be off (0) or "),D(1.0),S("-"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MAX_MINUTES")?,S(" whole minutes, got "),c.val(v_seconds_161),S(" s.")])])?);
}}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_163,true,Some(this),&[v_minutes_162,v_seconds_161])])?)?);
}
Ok(U)
}
// LeobogGm3HidClient_ui @ 485
fn v_LeobogGm3HidClient_ui_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_169=Cell::new(U);
let v_linked_170=Cell::new(U);
let v_config_171=Cell::new(U);
let v_refreshFailed_172=Cell::new(U);
let v_batteryPercent_173=Cell::new(U);
store(&v_product_169,arg(args,0));
store(&v_linked_170,arg(args,1));
store(&v_config_171,arg(args,2));
store(&v_refreshFailed_172,arg(args,3));
store(&v_batteryPercent_173,arg(args,4));
{
let v_scope_174=Cell::new(U);
let v_batteryNote_175=Cell::new(U);
let v_buttonNote_176=Cell::new(U);
let v_notes_177=Cell::new(U);
store(&v_scope_174,{if c.truth(c.get(v_product_169.get(),S("verified"))?){S("DPI stages, polling rate and button debounce are editable.")}else{S("These settings were captured on the 2.4 GHz receiver; this connection path is not hardware-verified yet.")}});
store(&v_batteryNote_175,{if c.truth(B(c.eq(v_batteryPercent_173.get(),Null))){S(" Battery level is not reported on this connection.")}else{S("")}});
store(&v_buttonNote_176,c.add(S(" Button assignments are write-only: the mouse cannot report them back, so"),{if c.truth(c.get(this,S("buttonTableKnown"))?){S(" the list follows writes made here.")}else{S(" the list shows factory defaults, not verified device bindings; the first remap requires confirmation to replace all unknown bindings.")}}));
store(&v_notes_177,c.add({if c.truth(v_refreshFailed_172.get()){S("The mouse did not answer a settings refresh — it may be asleep. Press a button on the mouse; the values below are the last ones it reported.")}else{{if c.truth(B(c.eq(v_linked_170.get(),B(false)))){S("The mouse is asleep, so the battery reading is the receiver's last value; press a button to wake it.")}else{{if c.truth(B(c.eq(v_config_171.get(),Null))){S("The mouse is not answering its configuration commands, so settings are read-only until it is awake; press a button on the mouse.")}else{c.add(v_scope_174.get(),v_buttonNote_176.get())}}}}}},v_batteryNote_175.get()));
return Ok(c.obj(&[(S("family"),S("leobog-gm3")),
(S("settingsReady"),B(!c.eq(v_config_171.get(),Null))),
(S("valuesVerified"),B(!c.eq(v_config_171.get(),Null))),
(S("forceShowBattery"),B(c.eq(c.get(v_product_169.get(),S("connection"))?,S("Wireless")))),
(S("showAdvancedSection"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("hideLodLow"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSingleDpi"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?),
(S("maxDpi"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MAX")?),
(S("stepDpi"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?)])),
(S("defaultDisplayName"),c.concat(&[S("LEOBOG "),c.get(v_product_169.get(),S("name"))?,S("")])),
(S("statusNote"),v_notes_177.get())]));
}
Ok(U)
}
// LeobogGm3HidClient_product @ 532
fn v_LeobogGm3HidClient_product_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// LeobogGm3HidClient_readLink @ 539
fn v_LeobogGm3HidClient_readLink_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_response_180=Cell::new(U);
store(&v_response_180,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildLinkRequest")?,U,&[])?,D(3.0),c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"WIRELESS_CONFIG_READ_DEADLINE_MS")?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_COMMAND")?])?)?);
return Ok(Flow::Return(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3ParseLink")?,U,&[v_response_180.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LeobogGm3HidClient_settingsForStatus @ 556
fn v_LeobogGm3HidClient_settingsForStatus_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_readDeadlineMs_182=Cell::new(U);
store(&v_readDeadlineMs_182,arg(args,0));
{
let v_cached_183=Cell::new(U);
store(&v_cached_183,c.get(this,S("configCache"))?);
if c.truth({let left=B(!c.eq(v_cached_183.get(),Null));if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(v_cached_183.get(),S("at"))?)),c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"CONFIG_CACHE_MS")?)<0.0)}else{left}}){{

return Ok(c.obj(&[(S("config"),c.get(v_cached_183.get(),S("config"))?),
(S("refreshFailed"),B(false))]));
}}
if c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("configRetryAfter"))?)<0.0)){{

return Ok(c.obj(&[(S("config"),{let left='v_opt_184: {c.get({let optional=v_cached_183.get();if optional.nil(){break 'v_opt_184 U;}optional},S("config"))?};if left.nil(){Null}else{left}}),
(S("refreshFailed"),B(!c.eq(v_cached_183.get(),Null)))]));
}}
if c.truth(c.method(this,S("operationQueuedBehind"),&[])?){{

return Ok(c.obj(&[(S("config"),{let left='v_opt_185: {c.get({let optional=v_cached_183.get();if optional.nil(){break 'v_opt_185 U;}optional},S("config"))?};if left.nil(){Null}else{left}}),
(S("refreshFailed"),B(!c.eq(v_cached_183.get(),Null)))]));
}}
{let result=match (||->Result<Flow,V>{{
let v_config_186=Cell::new(U);
store(&v_config_186,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3DecodeOnboard")?,U,&[c.wait(c.method(this,S("readOnboard"),&[D(3.0),v_readDeadlineMs_182.get(),B(true)])?)?])?);
if c.truth(B(c.eq(v_config_186.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The GM3 configuration block could not be decoded.")])?);}
let _={let obj=this;let key=S("configCache");c.set(obj,key,c.obj(&[(S("config"),v_config_186.get()),
(S("at"),c.method(c.global("Date"),S("now"),&[])?)]))?};
let _={let obj=this;let key=S("configRetryAfter");c.set(obj,key,D(0.0))?};
return Ok(Flow::Return(c.obj(&[(S("config"),v_config_186.get()),
(S("refreshFailed"),B(false))])));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("resetDevice"),&[])?)?;
let _={let obj=this;let key=S("configRetryAfter");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"CONFIG_RETRY_BACKOFF_MS")?))?};
return Ok(Flow::Return(c.obj(&[(S("config"),{let left='v_opt_187: {c.get({let optional=v_cached_183.get();if optional.nil(){break 'v_opt_187 U;}optional},S("config"))?};if left.nil(){Null}else{left}}),
(S("refreshFailed"),B(true))])));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LeobogGm3HidClient_resetDevice @ 585
fn v_LeobogGm3HidClient_resetDevice_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LeobogGm3HidClient_readOnboard @ 601
fn v_LeobogGm3HidClient_readOnboard_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_attempts_190=Cell::new(U);
let v_deadlineMs_191=Cell::new(U);
let v_yieldToQueue_192=Cell::new(U);
let v_v_193=arg(args,0);store(&v_attempts_190,if v_v_193.undef(){D(1.0)}else{v_v_193});
store(&v_deadlineMs_191,arg(args,1));
let v_v_194=arg(args,2);store(&v_yieldToQueue_192,if v_v_194.undef(){B(false)}else{v_v_194});
{
let v_response_195=Cell::new(U);
let v_payload_196=Cell::new(U);
store(&v_response_195,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildConfigReadRequest")?,U,&[])?,v_attempts_190.get(),v_deadlineMs_191.get(),c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_READ_COMMAND")?,v_yieldToQueue_192.get()])?)?);
store(&v_payload_196,c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3ParseConfig")?,U,&[v_response_195.get()])?);
if c.truth(B(c.eq(v_payload_196.get(),Null))){{

return Err(c.new_(c.global("Error"),&[S("The GM3 configuration reply did not match the captured format.")])?);
}}
return Ok(v_payload_196.get());
}
Ok(U)
}
// LeobogGm3HidClient_writeOnboard @ 609
fn v_LeobogGm3HidClient_writeOnboard_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_198=Cell::new(U);
store(&v_payload_198,arg(args,0));
{
let v_request_199=Cell::new(U);
store(&v_request_199,c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildConfigWriteRequest")?,U,&[v_payload_198.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?,c.get(c.method(v_request_199.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 632
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_deadlineMs_208=Cell::new(U);
store(&v_deadlineMs_208,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("readOnboard"),&[D(3.0),v_deadlineMs_208.get()])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_209=Cell::new(U);store(&v_error_209,caught);{

let _=c.wait(c.method(this,S("resetDevice"),&[])?)?;
return Err(v_error_209.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LeobogGm3HidClient_apply @ 627
fn v_LeobogGm3HidClient_apply_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_transform_201=Cell::new(U);
let v_verify_202=Cell::new(U);
let v_message_203=Cell::new(U);
store(&v_transform_201,arg(args,0));
store(&v_verify_202,arg(args,1));
store(&v_message_203,arg(args,2));
{
let v_readBlock_204=Cell::new(U);
let v_before_205=Cell::new(U);
let v_config_206=Cell::new(U);
store(&v_readBlock_204,c.func(v_callback_207,true,Some(this),&[]));
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_before_205,c.wait(c.call(v_readBlock_204.get(),U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"CONFIG_WRITE_DEADLINE_MS")?])?)?);
if c.truth(B(c.eq(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3DecodeOnboard")?,U,&[v_before_205.get()])?,Null))){{

return Err(c.new_(c.global("Error"),&[S("The GM3 configuration block did not read back cleanly, so nothing was written. Wake the mouse and try again.")])?);
}}
let _=c.wait(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"sleep")?,U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"WRITE_GAP_MS")?])?)?;
let _=c.wait(c.method(this,S("writeOnboard"),&[c.call(v_transform_201.get(),U,&[v_before_205.get()])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"sleep")?,U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_config_206,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3DecodeOnboard")?,U,&[c.wait(c.call(v_readBlock_204.get(),U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"WIRED_CONFIG_READ_DEADLINE_MS")?])?)?])?);
if c.truth({let left=B(c.eq(v_config_206.get(),Null));if !c.truth(left){B(!c.truth(c.call(v_verify_202.get(),U,&[v_config_206.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(S(c.typeof_(v_message_203.get())),S("function")))){c.call(v_message_203.get(),U,&[])?}else{v_message_203.get()}}])?);
}}
let _={let obj=this;let key=S("configCache");c.set(obj,key,c.obj(&[(S("config"),v_config_206.get()),
(S("at"),c.method(c.global("Date"),S("now"),&[])?)]))?};
let _={let obj=this;let key=S("configRetryAfter");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("lastStatusFlags");c.set(obj,key,c.obj(&[(S("linked"),{if c.truth(B(c.eq(c.get(c.get(this,S("lastStatusFlags"))?,S("linked"))?,B(false)))){B(true)}else{c.get(c.get(this,S("lastStatusFlags"))?,S("linked"))?}}),
(S("refreshFailed"),B(false))]))?};
}
Ok(U)
}
// LeobogGm3HidClient_tryBattery @ 673
fn v_LeobogGm3HidClient_tryBattery_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_budgetUntil_211=Cell::new(U);
store(&v_budgetUntil_211,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"WIRELESS_CONFIG_READ_DEADLINE_MS")?));
{let v_attempt_213=Cell::new(U);store(&v_attempt_213,D(0.0));'v_loop_212: while c.truth(B(c.cmp(v_attempt_213.get(),c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_212_next: {{
let v_remainingMs_214=Cell::new(U);
if c.truth({let left=B(c.cmp(v_attempt_213.get(),D(0.0))>0.0);if c.truth(left){c.method(this,S("operationQueuedBehind"),&[])?}else{left}}){break 'v_loop_212;}
if c.truth(B(c.cmp(v_attempt_213.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"sleep")?,U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"RESPONSE_DELAY_MS")?])?)?;}
store(&v_remainingMs_214,D(c.num(v_budgetUntil_211.get())-c.num(c.method(c.global("Date"),S("now"),&[])?)));
if c.truth(B(c.cmp(v_remainingMs_214.get(),D(0.0))<=0.0)){break 'v_loop_212;}
{let result=match (||->Result<Flow,V>{{
let v_response_215=Cell::new(U);
let v_percent_216=Cell::new(U);
store(&v_response_215,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildPowerRequest")?,U,&[])?,D(1.0),v_remainingMs_214.get(),c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_COMMAND")?])?)?);
store(&v_percent_216,c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3ParsePower")?,U,&[v_response_215.get()])?);
if c.truth(B(!c.eq(v_percent_216.get(),Null))){return Ok(Flow::Return(v_percent_216.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_212;},Flow::Continue=>{break 'v_loop_212_next;}}}
}}let _={let old=v_attempt_213.get();let new=c.add(old,D(1.0));store(&v_attempt_213,new);old};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 715
fn v_callback_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_231=Cell::new(U);
store(&v_view_231,arg(args,0));
Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_231.get(),S("buffer"))?,S("slice"),&[c.get(v_view_231.get(),S("byteOffset"))?,c.add(c.get(v_view_231.get(),S("byteOffset"))?,c.get(v_view_231.get(),S("byteLength"))?)])?])?)
}
// callback @ 733
fn v_callback_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_deadlineMs_220=caps[0];
let v_reject_238=caps[1];


{

let _={let obj=this;let key=S("abandonedReceive");c.set(obj,key,B(true))?};
let _=c.call(c.val(v_reject_238),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The GM3 did not answer within "),c.val(v_deadlineMs_220),S(" ms.")])])?])?;
}
Ok(U)
}
// callback @ 732
fn v_callback_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_deadlineMs_220=caps[0];
let v_remainingMs_234=caps[1];
let v_deadlineTimer_229=caps[2];
let v___237=Cell::new(U);
let v_reject_238=c.slot(U);
store(&v___237,arg(args,0));
c.assign(v_reject_238,arg(args,1));
{

let _={c.assign(v_deadlineTimer_229,c.call(c.global("setTimeout"),U,&[c.func(v_callback_239,false,Some(this),&[v_deadlineMs_220,v_reject_238]),c.val(v_remainingMs_234)])?)};
}
Ok(U)
}
// callback @ 754
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LeobogGm3HidClient_exchange @ 702
fn v_LeobogGm3HidClient_exchange_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_218=Cell::new(U);
let v_attempts_219=Cell::new(U);
let v_deadlineMs_220=c.slot(U);
let v_expectedCommand_221=Cell::new(U);
let v_yieldToQueue_222=Cell::new(U);
store(&v_request_218,arg(args,0));
store(&v_attempts_219,arg(args,1));
c.assign(v_deadlineMs_220,arg(args,2));
store(&v_expectedCommand_221,arg(args,3));
let v_v_223=arg(args,4);store(&v_yieldToQueue_222,if v_v_223.undef(){B(false)}else{v_v_223});
{
let v_lastError_224=Cell::new(U);
let v_deadlineAt_225=Cell::new(U);
store(&v_lastError_224,Null);
store(&v_deadlineAt_225,{if c.truth(B(c.eq(c.val(v_deadlineMs_220),U))){Null}else{c.add(c.method(c.global("Date"),S("now"),&[])?,c.val(v_deadlineMs_220))}});
{let v_attempt_227=Cell::new(U);store(&v_attempt_227,D(0.0));'v_loop_226: while c.truth(B(c.cmp(v_attempt_227.get(),v_attempts_219.get())<0.0)){c.step()?;'v_loop_226_next: {{

if c.truth({let left=v_yieldToQueue_222.get();if c.truth(left){c.method(this,S("operationQueuedBehind"),&[])?}else{left}}){break 'v_loop_226;}
if c.truth(B(c.cmp(v_attempt_227.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"sleep")?,U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"RESPONSE_DELAY_MS")?])?)?;}
{let result=match (||->Result<Flow,V>{{
let v_pending_228=Cell::new(U);
let v_deadlineTimer_229=c.slot(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?,c.get(c.method(v_request_218.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"sleep")?,U,&[c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_pending_228,c.method(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?])?,S("then"),&[c.func(v_callback_230,false,Some(this),&[])])?);
if c.truth(B(c.eq(v_deadlineAt_225.get(),Null))){{
let v_response_232=Cell::new(U);
store(&v_response_232,c.wait(v_pending_228.get())?);
if c.truth({let left=B(c.eq(v_expectedCommand_221.get(),U));if !c.truth(left){c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"responseMatchesCommand")?,U,&[v_response_232.get(),v_expectedCommand_221.get()])?}else{left}}){{

return Ok(Flow::Return(v_response_232.get()));
}}
let _={store(&v_lastError_224,c.new_(c.global("Error"),&[c.concat(&[S("The GM3 replied with command 0x"),{let left='v_opt_233: {{let recv=c.get(v_response_232.get(),D(2.0))?;if recv.nil(){break 'v_opt_233 U;}c.method(recv,S("toString"),&[D(16.0)])?}};if left.nil(){S("??")}else{left}},S(" instead of 0x"),c.method(v_expectedCommand_221.get(),S("toString"),&[D(16.0)])?,S(".")])])?)};
return Ok(Flow::Continue);
}}
c.assign(v_deadlineTimer_229,U);
{let result=(||->Result<Flow,V>{{
let v_remainingMs_234=c.slot(U);
let v_response_235=Cell::new(U);
c.assign(v_remainingMs_234,D(c.num(v_deadlineAt_225.get())-c.num(c.method(c.global("Date"),S("now"),&[])?)));
if c.truth(B(c.cmp(c.val(v_remainingMs_234),D(0.0))<=0.0)){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The GM3 did not answer within "),c.val(v_deadlineMs_220),S(" ms.")])])?);
}}
store(&v_response_235,c.wait(c.method(c.global("Promise"),S("race"),&[c.list(&[v_pending_228.get(),c.new_(c.global("Promise"),&[c.func(v_callback_236,false,Some(this),&[v_deadlineMs_220,v_remainingMs_234,v_deadlineTimer_229])])?])])?)?);
if c.truth({let left=B(c.eq(v_expectedCommand_221.get(),U));if !c.truth(left){c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"responseMatchesCommand")?,U,&[v_response_235.get(),v_expectedCommand_221.get()])?}else{left}}){{

return Ok(Flow::Return(v_response_235.get()));
}}
let _={store(&v_lastError_224,c.new_(c.global("Error"),&[c.concat(&[S("The GM3 replied with command 0x"),{let left='v_opt_240: {{let recv=c.get(v_response_235.get(),D(2.0))?;if recv.nil(){break 'v_opt_240 U;}c.method(recv,S("toString"),&[D(16.0)])?}};if left.nil(){S("??")}else{left}},S(" instead of 0x"),c.method(v_expectedCommand_221.get(),S("toString"),&[D(16.0)])?,S(".")])])?)};
}Ok(Flow::Next)})();{

if c.truth(B(!c.eq(c.val(v_deadlineTimer_229),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_deadlineTimer_229)])?;}
let _={let _=c.method(v_pending_228.get(),S("catch"),&[c.func(v_callback_241,false,Some(this),&[])])?;U};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_242=Cell::new(U);store(&v_error_242,caught);{

let _={store(&v_lastError_224,v_error_242.get())};
if c.truth({let left=B(!c.eq(v_deadlineAt_225.get(),Null));if c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadlineAt_225.get())>=0.0)}else{left}}){return Ok(Flow::Break);}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_226;},Flow::Continue=>{break 'v_loop_226_next;}}}
}}let _={let old=v_attempt_227.get();let new=c.add(old,D(1.0));store(&v_attempt_227,new);old};}}
return Err({if c.truth(B(c.is_a(v_lastError_224.get(),c.global("Error")))){v_lastError_224.get()}else{c.new_(c.global("Error"),&[S("The GM3 did not answer with a feature report.")])?}});
}
Ok(U)
}
// callback @ 769
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 769
fn v_callback_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// LeobogGm3HidClient_run @ 767
fn v_LeobogGm3HidClient_run_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_244=Cell::new(U);
store(&v_operation_244,arg(args,0));
{
let v_result_245=Cell::new(U);
store(&v_result_245,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_244.get(),v_operation_244.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_245.get(),S("then"),&[c.func(v_callback_246,false,Some(this),&[]),c.func(v_callback_247,false,Some(this),&[])])?)?};
let _={let obj=this;let key=S("queuedOperations");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
{let result=(||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(v_result_245.get())?));
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("queuedOperations");let old=c.get(obj,key)?;let new=D(c.num(old)-c.num(D(1.0)));c.set(obj,key,new)?;new};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// LeobogGm3HidClient_operationQueuedBehind @ 781
fn v_LeobogGm3HidClient_operationQueuedBehind_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.cmp(c.get(this,S("queuedOperations"))?,D(1.0))>0.0));
}
Ok(U)
}
// callback @ 176
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// LeobogGm3HidClient_fields @ 0
fn v_LeobogGm3HidClient_fields_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(2000.0))?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("configCache");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("configRetryAfter");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("pollRetryAfter");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("abandonedReceive");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("lastStatus");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastStatusFlags");c.set(obj,key,c.obj(&[(S("linked"),Null),
(S("refreshFailed"),B(false))]))?};
let _={let obj=this;let key=S("queuedOperations");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("buttonTable");c.set(obj,key,c.call(c.load("m_drivers_leobog_hid",super::m_drivers_leobog_hid::init,"defaultButtonTable")?,U,&[])?)?};
let _={let obj=this;let key=S("buttonTableKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("macros");c.set(obj,key,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SLOTS")?)]),c.func(v_callback_250,false,Some(this),&[])])?)?};
}
Ok(U)
}
