// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/angry-miao/am35-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_angry_miao_am35_hid","readOnlyStatus",c.func(v_readOnlyStatus_1,false,None,&[]));
c.define("m_drivers_angry_miao_am35_hid","hasReport",c.func(v_hasReport_16,false,None,&[]));
c.define("m_drivers_angry_miao_am35_hid","reportBytes",c.func(v_reportBytes_24,false,None,&[]));
c.define("m_drivers_angry_miao_am35_hid","delay",c.func(v_callback_38,false,Some(this),&[]));
c.define("m_drivers_angry_miao_am35_hid","REPLY_TIMEOUT_MS",D(1200.0));
c.define("m_drivers_angry_miao_am35_hid","REMOTE_REPLY_TIMEOUT_MS",D(3000.0));
c.define("m_drivers_angry_miao_am35_hid","EMPTY_READ_DELAY_MS",D(20.0));
c.define("m_drivers_angry_miao_am35_hid","BUSY_READ_DELAY_MS",D(80.0));
c.define("m_drivers_angry_miao_am35_hid","MOUSE_EFFECT_MODE",c.obj(&[(S("Solid"),S("Static")),
(S("Breathing"),S("Breathing single")),
(S("Neon"),S("Neon"))]));
c.define("m_drivers_angry_miao_am35_hid","RECEIVER_MODES",c.list(&[S("Static"),S("Breathing single")]));
c.define("m_drivers_angry_miao_am35_hid","SETTING_WRITES",c.new_(c.global("Set"),&[c.method(c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?])?,S("filter"),&[c.func(v_callback_45,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_42,false,Some(this),&[])])?])?);
c.define("m_drivers_angry_miao_am35_hid","AngryMiaoAm35HidClient",{let class=c.class("AngryMiaoAm35HidClient",c.load("m_drivers_angry_miao_base",super::m_drivers_angry_miao_base::init,"AngryMiaoHidClient")?,c.func(v_AngryMiaoAm35HidClient_fields_342,false,None,&[]),c.func(v_AngryMiaoAm35HidClient_constructor_48,false,None,&[]),&[(true,false,"isSupported",c.func(v_AngryMiaoAm35HidClient_isSupported_50,false,None,&[])),
(false,true,"model",c.func(v_AngryMiaoAm35HidClient_model_54,false,None,&[])),
(false,false,"wireKey",c.func(v_AngryMiaoAm35HidClient_wireKey_55,false,None,&[])),
(false,true,"useFeature",c.func(v_AngryMiaoAm35HidClient_useFeature_57,false,None,&[])),
(false,true,"reportSize",c.func(v_AngryMiaoAm35HidClient_reportSize_58,false,None,&[])),
(false,false,"send",c.func(v_AngryMiaoAm35HidClient_send_60,false,None,&[])),
(false,false,"pollFeature",c.func(v_AngryMiaoAm35HidClient_pollFeature_83,true,None,&[])),
(false,false,"waitForInput",c.func(v_AngryMiaoAm35HidClient_waitForInput_101,false,None,&[])),
(false,false,"connectReceiver",c.func(v_AngryMiaoAm35HidClient_connectReceiver_124,true,None,&[])),
(false,false,"write",c.func(v_AngryMiaoAm35HidClient_write_131,true,None,&[])),
(false,false,"readRate",c.func(v_AngryMiaoAm35HidClient_readRate_142,true,None,&[])),
(false,false,"readDebounce",c.func(v_AngryMiaoAm35HidClient_readDebounce_143,true,None,&[])),
(false,false,"readFlag",c.func(v_AngryMiaoAm35HidClient_readFlag_144,true,None,&[])),
(false,false,"readSleep",c.func(v_AngryMiaoAm35HidClient_readSleep_146,true,None,&[])),
(false,false,"readBlastMode",c.func(v_AngryMiaoAm35HidClient_readBlastMode_147,true,None,&[])),
(false,false,"getDpi",c.func(v_AngryMiaoAm35HidClient_getDpi_148,true,None,&[])),
(false,false,"readNv",c.func(v_AngryMiaoAm35HidClient_readNv_150,true,None,&[])),
(false,false,"readMouseLight",c.func(v_AngryMiaoAm35HidClient_readMouseLight_152,true,None,&[])),
(false,false,"readReceiverLight",c.func(v_AngryMiaoAm35HidClient_readReceiverLight_155,true,None,&[])),
(false,false,"readVersion",c.func(v_AngryMiaoAm35HidClient_readVersion_157,true,None,&[])),
(false,false,"readButton",c.func(v_AngryMiaoAm35HidClient_readButton_161,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_AngryMiaoAm35HidClient_readButtonMappings_164,true,None,&[])),
(false,false,"applySettings",c.func(v_AngryMiaoAm35HidClient_applySettings_170,true,None,&[])),
(false,false,"writeBlastMode",c.func(v_AngryMiaoAm35HidClient_writeBlastMode_200,true,None,&[])),
(false,false,"writeDpiStage",c.func(v_AngryMiaoAm35HidClient_writeDpiStage_204,true,None,&[])),
(false,false,"writeActiveDpiStage",c.func(v_AngryMiaoAm35HidClient_writeActiveDpiStage_217,true,None,&[])),
(false,false,"writeDpiStageCount",c.func(v_AngryMiaoAm35HidClient_writeDpiStageCount_224,true,None,&[])),
(false,false,"writeButtonMapping",c.func(v_AngryMiaoAm35HidClient_writeButtonMapping_229,true,None,&[])),
(false,false,"setLighting",c.func(v_AngryMiaoAm35HidClient_setLighting_239,false,None,&[])),
(false,false,"writeMouseLight",c.func(v_AngryMiaoAm35HidClient_writeMouseLight_242,true,None,&[])),
(false,false,"writeReceiverLight",c.func(v_AngryMiaoAm35HidClient_writeReceiverLight_250,true,None,&[])),
(false,false,"readMouseColor",c.func(v_AngryMiaoAm35HidClient_readMouseColor_263,true,None,&[])),
(false,false,"mouseLighting",c.func(v_AngryMiaoAm35HidClient_mouseLighting_265,false,None,&[])),
(false,false,"receiverLighting",c.func(v_AngryMiaoAm35HidClient_receiverLighting_269,false,None,&[])),
(false,false,"stageColors",c.func(v_AngryMiaoAm35HidClient_stageColors_274,true,None,&[])),
(false,false,"readStatus",c.func(v_AngryMiaoAm35HidClient_readStatus_284,true,None,&[])),
(false,false,"readStatusNow",c.func(v_AngryMiaoAm35HidClient_readStatusNow_287,true,None,&[])),
(false,false,"receiverOnlyStatus",c.func(v_AngryMiaoAm35HidClient_receiverOnlyStatus_337,true,None,&[]))]);c.set(class,S("family"),S("am35"))?;class});
c.define("m_drivers_angry_miao_am35_hid","AngryMiaoAm30R2HidClient",{let class=c.class("AngryMiaoAm30R2HidClient",c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm35HidClient")?,U,U,&[(false,true,"model",c.func(v_AngryMiaoAm30R2HidClient_model_343,false,None,&[])),
(false,false,"wireKey",c.func(v_AngryMiaoAm30R2HidClient_wireKey_344,false,None,&[]))]);c.set(class,S("family"),S("am30r2"))?;class});
Ok(U)
}
// readOnlyStatus @ 19
fn v_readOnlyStatus_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_2=Cell::new(U);
store(&v_status_2,arg(args,0));
{
let v_lighting_3=Cell::new(U);
let v_lightingZones_4=Cell::new(U);
let v_turboMode_5=Cell::new(U);
let v_buttonOptions_6=Cell::new(U);
let v_defaultButtonMappings_7=Cell::new(U);
let v_fixedButtons_8=Cell::new(U);
let v_readings_9=Cell::new(U);
let v_dpiStageEditor_10=Cell::new(U);
let v_ui_11=Cell::new(U);
let v_v_12=v_status_2.get();store(&v_lighting_3,c.get(v_v_12,S("lighting"))?);store(&v_lightingZones_4,c.get(v_v_12,S("lightingZones"))?);store(&v_turboMode_5,c.get(v_v_12,S("turboMode"))?);store(&v_buttonOptions_6,c.get(v_v_12,S("buttonOptions"))?);store(&v_defaultButtonMappings_7,c.get(v_v_12,S("defaultButtonMappings"))?);store(&v_fixedButtons_8,c.get(v_v_12,S("fixedButtons"))?);store(&v_readings_9,c.except(v_v_12,&[S("lighting"),S("lightingZones"),S("turboMode"),S("buttonOptions"),S("defaultButtonMappings"),S("fixedButtons")])?);
let v_v_13={let left=c.get(v_status_2.get(),S("ui"))?;if left.nil(){c.obj(&[])}else{left}};store(&v_dpiStageEditor_10,c.get(v_v_13,S("dpiStageEditor"))?);store(&v_ui_11,c.except(v_v_13,&[S("dpiStageEditor")])?);
return Ok({let v_obj_14=c.obj(&[]);c.copy(v_obj_14,v_readings_9.get())?;
c.set(v_obj_14,S("ui"),{let v_obj_15=c.obj(&[]);c.copy(v_obj_15,v_ui_11.get())?;
c.set(v_obj_15,S("settingsReady"),B(false))?;
c.set(v_obj_15,S("valuesVerified"),B(!c.truth(c.get(v_ui_11.get(),S("receiverOnly"))?)))?;
c.set(v_obj_15,S("pollingReadOnly"),B(true))?;
c.copy(v_obj_15,{if c.truth(c.get(v_ui_11.get(),S("receiverOnly"))?){c.obj(&[])}else{c.obj(&[(S("statusNote"),S("OpenMouse reads this mouse but does not change it yet. Run Hardware test and share the report so settings can be turned on."))])}})?;v_obj_15})?;v_obj_14});
}
Ok(U)
}
// callback @ 36
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_19=caps[0];
let v_r_23=Cell::new(U);
store(&v_r_23,arg(args,0));
Ok(B(c.eq(c.get(v_r_23.get(),S("reportId"))?,c.val(v_id_19))))
}
// callback @ 36
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_19=caps[0];
let v_kind_18=caps[1];
let v_c_21=Cell::new(U);
store(&v_c_21,arg(args,0));
Ok({let left=c.method({let left=c.get(v_c_21.get(),c.val(v_kind_18))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_22,false,Some(this),&[v_id_19])])?;if !c.truth(left){c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"hasReport")?,U,&[{let left=c.get(v_c_21.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},c.val(v_kind_18),c.val(v_id_19)])?}else{left}})
}
// hasReport @ 35
fn v_hasReport_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_17=Cell::new(U);
let v_kind_18=c.slot(U);
let v_id_19=c.slot(U);
store(&v_collections_17,arg(args,0));
c.assign(v_kind_18,arg(args,1));
c.assign(v_id_19,arg(args,2));
{

return Ok(c.method(v_collections_17.get(),S("some"),&[c.func(v_callback_20,false,Some(this),&[v_id_19,v_kind_18])])?);
}
Ok(U)
}
// callback @ 40
fn v_callback_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_27=caps[0];
let v_r_33=Cell::new(U);
store(&v_r_33,arg(args,0));
Ok(B(c.eq(c.get(v_r_33.get(),S("reportId"))?,c.val(v_id_27))))
}
// callback @ 42
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_36=Cell::new(U);
let v_item_37=Cell::new(U);
store(&v_sum_36,arg(args,0));
store(&v_item_37,arg(args,1));
Ok(c.add(v_sum_36.get(),D(c.num({let left=c.get(v_item_37.get(),S("reportSize"))?;if left.nil(){D(0.0)}else{left}})*c.num({let left=c.get(v_item_37.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// reportBytes @ 38
fn v_reportBytes_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_25=Cell::new(U);
let v_kind_26=Cell::new(U);
let v_id_27=c.slot(U);
store(&v_collections_25,arg(args,0));
store(&v_kind_26,arg(args,1));
c.assign(v_id_27,arg(args,2));
{

{'v_loop_28: for elem in c.items(v_collections_25.get())?{c.step()?;let v_c_29=Cell::new(U);store(&v_c_29,elem);'v_loop_28_next: {{
let v_report_30=Cell::new(U);
let v_nested_31=Cell::new(U);
store(&v_report_30,c.method({let left=c.get(v_c_29.get(),v_kind_26.get())?;if left.nil(){c.list(&[])}else{left}},S("find"),&[c.func(v_callback_32,false,Some(this),&[v_id_27])])?);
if c.truth(v_report_30.get()){{
let v_bits_34=Cell::new(U);
store(&v_bits_34,c.method({let left=c.get(v_report_30.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_35,false,Some(this),&[]),D(0.0)])?);
return Ok({if c.truth(B(c.cmp(v_bits_34.get(),D(0.0))>0.0)){c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_34.get())/c.num(D(8.0)))])?}else{Null}});
}}
store(&v_nested_31,c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"reportBytes")?,U,&[{let left=c.get(v_c_29.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},v_kind_26.get(),c.val(v_id_27)])?);
if c.truth(B(!c.eq(v_nested_31.get(),Null))){return Ok(v_nested_31.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 3
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_39=caps[0];
let v_resolve_41=Cell::new(U);
store(&v_resolve_41,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_41.get(),c.val(v_ms_39)])?)
}
// callback @ 3
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_39=c.slot(U);
c.assign(v_ms_39,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_40,false,Some(this),&[v_ms_39])])?)
}
// callback @ 17
fn v_callback_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_43=Cell::new(U);
let v_v_44=arg(args,0);store(&v_command_43,c.get(v_v_44,D(1.0))?);
Ok(v_command_43.get())
}
// callback @ 17
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_46=Cell::new(U);
let v_v_47=arg(args,0);store(&v_name_46,c.get(v_v_47,D(0.0))?);
Ok({let left=c.method(v_name_46.get(),S("startsWith"),&[S("SET_")])?;if c.truth(left){B(!c.eq(v_name_46.get(),S("SET_DONGLE_LINK_TYPE")))}else{left}})
}
// AngryMiaoAm35HidClient_constructor @ 64
fn v_AngryMiaoAm35HidClient_constructor_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_49=Cell::new(U);
store(&v_device_49,arg(args,0));
{

let _=c.base(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"AngryMiaoAm35HidClient")?,this,&[v_device_49.get()])?;
let _={let obj=this;let key=S("product");c.set(obj,key,{let left=c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35Product")?,U,&[c.get(v_device_49.get(),S("vendorId"))?,c.get(v_device_49.get(),S("productId"))?])?;if left.nil(){c.obj(&[(S("family"),S("am35")),
(S("role"),S("mouse"))])}else{left}})?};
let _={let obj=this;let key=S("isReceiver");c.set(obj,key,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35IsReceiver")?,U,&[c.get(this,S("product"))?,c.get(v_device_49.get(),S("productName"))?])?)?};
}
Ok(U)
}
// AngryMiaoAm35HidClient_isSupported @ 70
fn v_AngryMiaoAm35HidClient_isSupported_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_51=Cell::new(U);
store(&v_device_51,arg(args,0));
{
let v_product_52=Cell::new(U);
let v_collections_53=Cell::new(U);
store(&v_product_52,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35Product")?,U,&[c.get(v_device_51.get(),S("vendorId"))?,c.get(v_device_51.get(),S("productId"))?])?);
if c.truth({let left=B(!c.truth(v_product_52.get()));if !c.truth(left){B(!c.eq(c.get(v_product_52.get(),S("family"))?,c.get(this,S("family"))?))}else{left}}){return Ok(B(false));}
store(&v_collections_53,{let left=c.get(v_device_51.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}});
return Ok({let left=c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"hasReport")?,U,&[v_collections_53.get(),S("featureReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?])?;if !c.truth(left){{let left=c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"hasReport")?,U,&[v_collections_53.get(),S("outputReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_OUTPUT_REPORT")?])?;if c.truth(left){c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"hasReport")?,U,&[v_collections_53.get(),S("inputReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_INPUT_REPORT")?])?}else{left}}}else{left}});
}
Ok(U)
}
// AngryMiaoAm35HidClient_model @ 79
fn v_AngryMiaoAm35HidClient_model_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"ANGRY_MIAO_INFINITY_97_MODEL")?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_wireKey @ 83
fn v_AngryMiaoAm35HidClient_wireKey_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_56=Cell::new(U);
store(&v_slot_56,arg(args,0));
{

return Ok(v_slot_56.get());
}
Ok(U)
}
// AngryMiaoAm35HidClient_useFeature @ 88
fn v_AngryMiaoAm35HidClient_useFeature_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(S(c.typeof_(c.get(c.get(this,S("device"))?,S("sendFeatureReport"))?)),S("function")));if c.truth(left){c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"hasReport")?,U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("featureReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?])?}else{left}});
}
Ok(U)
}
// AngryMiaoAm35HidClient_reportSize @ 92
fn v_AngryMiaoAm35HidClient_reportSize_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_declared_59=Cell::new(U);
store(&v_declared_59,{if c.truth(c.get(this,S("useFeature"))?){c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"reportBytes")?,U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("featureReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?])?}else{c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"reportBytes")?,U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},S("outputReports"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_OUTPUT_REPORT")?])?}});
return Ok(c.method(c.global("Math"),S("max"),&[{let left=v_declared_59.get();if left.nil(){D(0.0)}else{left}},c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_REPORT_SIZE")?])?);
}
Ok(U)
}
// callback @ 126
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 111
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_options_63=caps[0];
let v_command_61=caps[1];
let v_remote_70=caps[2];
let v_deviceId_69=caps[3];
let v_frame_68=caps[4];


{
let v_replyNow_73=Cell::new(U);
let v_reports_74=Cell::new(U);
let v_reply_75=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_replyNow_73,{if c.truth(B(c.eq(c.get(c.val(v_options_63),S("reply"))?,B(false)))){Null}else{{if c.truth(c.get(this,S("useFeature"))?){Null}else{c.method(this,S("waitForInput"),&[c.val(v_command_61),c.val(v_remote_70)])?}}}});
store(&v_reports_74,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35Reports")?,U,&[c.val(v_deviceId_69),c.val(v_frame_68),c.get(this,S("reportSize"))?])?);
{let result=match (||->Result<Flow,V>{{

{'v_loop_76: for elem in c.items(c.method(v_reports_74.get(),S("entries"),&[])?)?{c.step()?;let v_i_77=Cell::new(U);
let v_report_78=Cell::new(U);let v_v_79=elem;store(&v_i_77,c.get(v_v_79,D(0.0))?);store(&v_report_78,c.get(v_v_79,D(1.0))?);'v_loop_76_next: {{

if c.truth(B(c.cmp(v_i_77.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"delay")?,U,&[D(1.0)])?)?;}
if c.truth(c.get(this,S("useFeature"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?,v_report_78.get()])?)?;}else{let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_OUTPUT_REPORT")?,v_report_78.get()])?)?;}
}}}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_80=Cell::new(U);store(&v_error_80,caught);{

let _='v_opt_81: {{let recv=v_replyNow_73.get();if recv.nil(){break 'v_opt_81 U;}c.method(recv,S("catch"),&[c.func(v_callback_82,false,Some(this),&[])])?}};
return Err(v_error_80.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth(B(c.eq(c.get(c.val(v_options_63),S("reply"))?,B(false)))){return Ok(c.list(&[]));}
store(&v_reply_75,{if c.truth(v_replyNow_73.get()){c.wait(v_replyNow_73.get())?}else{c.wait(c.method(this,S("pollFeature"),&[c.val(v_command_61),c.val(v_remote_70)])?)?}});
if c.truth({let left=B(!c.eq(c.get(c.val(v_options_63),S("status"))?,B(false)));if c.truth(left){B(!c.eq(c.get(c.get(v_reply_75.get(),S("payload"))?,D(0.0))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse refused RACE command 0x"),c.method(c.val(v_command_61),S("toString"),&[D(16.0)])?,S(" (status "),{let left=c.get(c.get(v_reply_75.get(),S("payload"))?,D(0.0))?;if left.nil(){S("none")}else{left}},S(").")])])?);
}}
return Ok(c.get(v_reply_75.get(),S("payload"))?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_send @ 99
fn v_AngryMiaoAm35HidClient_send_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_61=c.slot(U);
let v_payload_62=Cell::new(U);
let v_options_63=c.slot(U);
c.assign(v_command_61,arg(args,0));
let v_v_64=arg(args,1);store(&v_payload_62,if v_v_64.undef(){c.list(&[])}else{v_v_64});
let v_v_65=arg(args,2);c.assign(v_options_63,if v_v_65.undef(){c.obj(&[])}else{v_v_65});
{
let v_brand_66=Cell::new(U);
let v_model_67=Cell::new(U);
let v_frame_68=c.slot(U);
let v_deviceId_69=c.slot(U);
let v_remote_70=c.slot(U);
let v_v_71=c.get(this,S("model"))?;store(&v_brand_66,c.get(v_v_71,S("brand"))?);store(&v_model_67,c.get(v_v_71,S("model"))?);
if c.truth({let left=B(!c.truth(c.get(this,S("writable"))?));if c.truth(left){c.method(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"SETTING_WRITES")?,S("has"),&[c.val(v_command_61)])?}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("OpenMouse only reads the "),v_brand_66.get(),S(" "),v_model_67.get(),S(" until an owner confirms it with Hardware test.")])])?])?);
}}
if c.truth({let left={let left=c.get(this,S("isReceiver"))?;if c.truth(left){B(c.eq(c.get(c.val(v_options_63),S("device"))?,U))}else{left}};if c.truth(left){B(c.eq(c.get(this,S("remoteDevice"))?,Null))}else{left}}){{

return Ok(c.method(c.global("Promise"),S("reject"),&[c.new_(c.global("Error"),&[c.concat(&[S("The "),v_brand_66.get(),S(" "),v_model_67.get(),S(" is not linked through the receiver; read its status first.")])])?])?);
}}
c.assign(v_frame_68,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35Frame")?,U,&[c.val(v_command_61),v_payload_62.get()])?);
c.assign(v_deviceId_69,{let left={let left=c.get(c.val(v_options_63),S("device"))?;if left.nil(){c.get(this,S("remoteDevice"))?}else{left}};if left.nil(){c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?}else{left}});
c.assign(v_remote_70,{let left=B(c.cmp(c.val(v_deviceId_69),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_REMOTE_DEVICE")?)>=0.0);if !c.truth(left){{let left=c.get(this,S("isReceiver"))?;if c.truth(left){B(c.eq(c.get(c.val(v_options_63),S("device"))?,U))}else{left}}}else{left}});
return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_72,true,Some(this),&[v_options_63,v_command_61,v_remote_70,v_deviceId_69,v_frame_68])])?);
}
Ok(U)
}
// callback @ 162
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_84=caps[0];
let v_f_98=Cell::new(U);
store(&v_f_98,arg(args,0));
Ok({let left=B(c.eq(c.get(v_f_98.get(),S("command"))?,c.val(v_command_84)));if c.truth(left){B(!c.truth(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35IsVersionAck")?,U,&[v_f_98.get()])?))}else{left}})
}
// AngryMiaoAm35HidClient_pollFeature @ 139
fn v_AngryMiaoAm35HidClient_pollFeature_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_84=c.slot(U);
let v_remote_85=Cell::new(U);
c.assign(v_command_84,arg(args,0));
store(&v_remote_85,arg(args,1));
{
let v_budget_86=Cell::new(U);
let v_attempts_87=Cell::new(U);
let v_start_88=Cell::new(U);
let v_partial_89=Cell::new(U);
store(&v_budget_86,{if c.truth(v_remote_85.get()){c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"REMOTE_REPLY_TIMEOUT_MS")?}else{c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"REPLY_TIMEOUT_MS")?}});
store(&v_attempts_87,c.method(c.global("Math"),S("max"),&[{if c.truth(v_remote_85.get()){D(48.0)}else{D(8.0)}},c.add(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_budget_86.get())/c.num(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"EMPTY_READ_DELAY_MS")?))])?,D(2.0))])?);
store(&v_start_88,c.method(c.global("performance"),S("now"),&[])?);
store(&v_partial_89,c.list(&[]));
{let v_attempt_91=Cell::new(U);store(&v_attempt_91,D(0.0));'v_loop_90: while c.truth({let left=B(c.cmp(v_attempt_91.get(),v_attempts_87.get())<0.0);if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("performance"),S("now"),&[])?)-c.num(v_start_88.get())),v_budget_86.get())<0.0)}else{left}}){c.step()?;'v_loop_90_next: {{
let v_data_92=Cell::new(U);
let v_chunk_93=Cell::new(U);
let v_frames_94=Cell::new(U);
let v_match_95=Cell::new(U);
store(&v_data_92,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_data_92,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_96=Cell::new(U);store(&v_error_96,caught);{

if c.truth({let left=B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?));if !c.truth(left){B(!c.truth(c.method(c.pattern("Failed to (?:receive|read) (?:the |a )?feature report","i"),S("test"),&[c.call(c.global("String"),U,&[v_error_96.get()])?])?))}else{left}}){return Err(v_error_96.get());}
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"delay")?,U,&[c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"EMPTY_READ_DELAY_MS")?])?)?;
return Ok(Flow::Continue);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_90;},Flow::Continue=>{break 'v_loop_90_next;}}}
store(&v_chunk_93,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ReportChunk")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_FEATURE_REPORT")?,c.new_(c.global("Uint8Array"),&[c.get(v_data_92.get(),S("buffer"))?,c.get(v_data_92.get(),S("byteOffset"))?,c.get(v_data_92.get(),S("byteLength"))?])?])?);
if c.truth(B(c.eq(c.get(v_chunk_93.get(),S("length"))?,D(0.0)))){{

let _=c.wait(c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"delay")?,U,&[c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"EMPTY_READ_DELAY_MS")?])?)?;
break 'v_loop_90_next;
}}
store(&v_frames_94,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrames")?,U,&[v_chunk_93.get()])?);
store(&v_match_95,c.method(v_frames_94.get(),S("find"),&[c.func(v_callback_97,false,Some(this),&[v_command_84])])?);
if c.truth(v_match_95.get()){return Ok(v_match_95.get());}
if c.truth({let left={let left=B(c.cmp(c.get(v_partial_89.get(),S("length"))?,D(0.0))>0.0);if !c.truth(left){B(c.eq(c.get(v_chunk_93.get(),D(0.0))?,D(5.0)))}else{left}};if !c.truth(left){B(c.eq(c.get(v_chunk_93.get(),D(0.0))?,D(21.0)))}else{left}}){{
let v_joined_99=Cell::new(U);
let _=c.method(v_partial_89.get(),S("push"),&{let mut v_v_100=Vec::new();v_v_100.extend(c.items(v_chunk_93.get())?);v_v_100})?;
store(&v_joined_99,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrame")?,U,&[v_partial_89.get()])?);
if c.truth(v_joined_99.get()){{

let _={store(&v_partial_89,c.list(&[]))};
if c.truth({let left=B(c.eq(c.get(v_joined_99.get(),S("command"))?,c.val(v_command_84)));if c.truth(left){B(!c.truth(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35IsVersionAck")?,U,&[v_joined_99.get()])?))}else{left}}){return Ok(v_joined_99.get());}
}}
}}
let _=c.wait(c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"delay")?,U,&[{if c.truth({let left=B(c.cmp(c.get(v_partial_89.get(),S("length"))?,D(0.0))>0.0);if !c.truth(left){B(c.cmp(c.get(v_frames_94.get(),S("length"))?,D(0.0))>0.0)}else{left}}){D(1.0)}else{c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"BUSY_READ_DELAY_MS")?}}])?)?;
}}let _={let old=v_attempt_91.get();let new=c.add(old,D(1.0));store(&v_attempt_91,new);old};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not answer RACE command 0x"),c.method(c.val(v_command_84),S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// callback @ 182
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_111=caps[0];
let v_onReport_110=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_111)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_110)])?;
}
Ok(U)
}
// callback @ 186
fn v_callback_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_108=caps[0];
let v_resolve_105=caps[1];
let v_reply_114=Cell::new(U);
store(&v_reply_114,arg(args,0));
{

let _=c.call(c.val(v_cleanup_108),U,&[])?;
let _=c.call(c.val(v_resolve_105),U,&[v_reply_114.get()])?;
}
Ok(U)
}
// callback @ 194
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_102=caps[0];
let v_f_121=Cell::new(U);
store(&v_f_121,arg(args,0));
Ok({let left=B(c.eq(c.get(v_f_121.get(),S("command"))?,c.val(v_command_102)));if c.truth(left){B(!c.truth(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35IsVersionAck")?,U,&[v_f_121.get()])?))}else{left}})
}
// callback @ 190
fn v_callback_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_102=caps[0];
let v_done_109=caps[1];
let v_partial_107=caps[2];
let v_event_116=Cell::new(U);
store(&v_event_116,arg(args,0));
{
let v_chunk_117=Cell::new(U);
let v_match_118=Cell::new(U);
let v_joined_119=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_116.get(),S("reportId"))?,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_INPUT_REPORT")?))){return Ok(U);}
store(&v_chunk_117,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ReportChunk")?,U,&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_INPUT_REPORT")?,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_116.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_116.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_116.get(),S("data"))?,S("byteLength"))?])?])?);
store(&v_match_118,c.method(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrames")?,U,&[v_chunk_117.get()])?,S("find"),&[c.func(v_callback_120,false,Some(this),&[v_command_102])])?);
if c.truth(v_match_118.get()){return Ok(c.call(c.val(v_done_109),U,&[v_match_118.get()])?);}
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_partial_107),S("length"))?,D(0.0)));if c.truth(left){B(!c.eq(c.get(v_chunk_117.get(),D(0.0))?,D(5.0)))}else{left}};if c.truth(left){B(!c.eq(c.get(v_chunk_117.get(),D(0.0))?,D(21.0)))}else{left}}){return Ok(U);}
let _=c.method(c.val(v_partial_107),S("push"),&{let mut v_v_122=Vec::new();v_v_122.extend(c.items(v_chunk_117.get())?);v_v_122})?;
store(&v_joined_119,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ParseFrame")?,U,&[c.val(v_partial_107)])?);
if c.truth(B(!c.truth(v_joined_119.get()))){return Ok(U);}
let _={c.assign(v_partial_107,c.list(&[]))};
if c.truth({let left=B(c.eq(c.get(v_joined_119.get(),S("command"))?,c.val(v_command_102)));if c.truth(left){B(!c.truth(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35IsVersionAck")?,U,&[v_joined_119.get()])?))}else{left}}){let _=c.call(c.val(v_done_109),U,&[v_joined_119.get()])?;}
}
Ok(U)
}
// callback @ 207
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_108=caps[0];
let v_command_102=caps[1];
let v_reject_106=caps[2];


{

let _=c.call(c.val(v_cleanup_108),U,&[])?;
let _=c.call(c.val(v_reject_106),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not answer RACE command 0x"),c.method(c.val(v_command_102),S("toString"),&[D(16.0)])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 180
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_102=caps[0];
let v_remote_103=caps[1];
let v_resolve_105=c.slot(U);
let v_reject_106=c.slot(U);
c.assign(v_resolve_105,arg(args,0));
c.assign(v_reject_106,arg(args,1));
{
let v_partial_107=c.slot(U);
let v_cleanup_108=c.slot(U);
let v_done_109=c.slot(U);
let v_onReport_110=c.slot(U);
let v_timer_111=c.slot(U);
c.assign(v_partial_107,c.list(&[]));
c.assign(v_cleanup_108,c.func(v_callback_112,false,Some(this),&[v_timer_111,v_onReport_110]));
c.assign(v_done_109,c.func(v_callback_113,false,Some(this),&[v_cleanup_108,v_resolve_105]));
c.assign(v_onReport_110,c.func(v_callback_115,false,Some(this),&[v_command_102,v_done_109,v_partial_107]));
c.assign(v_timer_111,c.call(c.global("setTimeout"),U,&[c.func(v_callback_123,false,Some(this),&[v_cleanup_108,v_command_102,v_reject_106]),{if c.truth(c.val(v_remote_103)){c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"REMOTE_REPLY_TIMEOUT_MS")?}else{c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"REPLY_TIMEOUT_MS")?}}])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_110)])?;
}
Ok(U)
}
// AngryMiaoAm35HidClient_waitForInput @ 179
fn v_AngryMiaoAm35HidClient_waitForInput_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_102=c.slot(U);
let v_remote_103=c.slot(U);
c.assign(v_command_102,arg(args,0));
c.assign(v_remote_103,arg(args,1));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_104,false,Some(this),&[v_command_102,v_remote_103])])?);
}
Ok(U)
}
// callback @ 231
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_d_129=Cell::new(U);
store(&v_d_129,arg(args,0));
Ok(B(c.cmp(c.get(v_d_129.get(),S("deviceId"))?,D(0.0))>0.0))
}
// AngryMiaoAm35HidClient_connectReceiver @ 219
fn v_AngryMiaoAm35HidClient_connectReceiver_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_local_125=Cell::new(U);
let v_listed_126=Cell::new(U);
let v_paired_127=Cell::new(U);
if c.truth({let left=B(!c.truth(c.get(this,S("isReceiver"))?));if !c.truth(left){B(!c.eq(c.get(this,S("remoteDevice"))?,Null))}else{left}}){return Ok(B(true));}
if c.truth(B(!c.truth(c.get(this,S("useFeature"))?))){{

let _={let obj=this;let key=S("remoteDevice");c.set(obj,key,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?)?};
return Ok(B(true));
}}
store(&v_local_125,c.obj(&[(S("device"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?)]));
let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_DONGLE_MODE"))?,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_DONGLE_MODE_QUERY")?,v_local_125.get()])?)?;
let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_DONGLE_LINK_TYPE"))?,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_DONGLE_LINK_TYPE")?,v_local_125.get()])?)?;
store(&v_listed_126,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeDeviceList")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_DONGLE_DEVICE_LIST"))?,c.list(&[]),v_local_125.get()])?)?])?);
store(&v_paired_127,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeDeviceList")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_DONGLE_PAIRED_LIST"))?,c.list(&[]),v_local_125.get()])?)?])?);
if c.truth(B(!c.truth(c.method(c.list(&{let mut v_v_130=Vec::new();v_v_130.extend(c.items(v_listed_126.get())?);v_v_130.extend(c.items(v_paired_127.get())?);v_v_130}),S("some"),&[c.func(v_callback_128,false,Some(this),&[])])?))){return Ok(B(false));}
let _={let obj=this;let key=S("remoteDevice");c.set(obj,key,c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_REMOTE_DEVICE")?)?};
return Ok(B(true));
}
Ok(U)
}
// callback @ 237
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_139=Cell::new(U);
let v_b_140=Cell::new(U);
store(&v_a_139,arg(args,0));
store(&v_b_140,arg(args,1));
Ok(B(c.eq(v_a_139.get(),v_b_140.get())))
}
// AngryMiaoAm35HidClient_write @ 237
fn v_AngryMiaoAm35HidClient_write_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_132=Cell::new(U);
let v_set_133=Cell::new(U);
let v_read_134=Cell::new(U);
let v_expected_135=Cell::new(U);
let v_same_136=Cell::new(U);
store(&v_what_132,arg(args,0));
store(&v_set_133,arg(args,1));
store(&v_read_134,arg(args,2));
store(&v_expected_135,arg(args,3));
let v_v_137=arg(args,4);store(&v_same_136,if v_v_137.undef(){c.func(v_callback_138,false,Some(this),&[])}else{v_v_137});
{
let v_kept_141=Cell::new(U);
let _=c.wait(c.call(v_set_133.get(),U,&[])?)?;
store(&v_kept_141,c.wait(c.call(v_read_134.get(),U,&[])?)?);
if c.truth(B(!c.truth(c.call(v_same_136.get(),U,&[v_kept_141.get(),v_expected_135.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the change: "),v_what_132.get(),S(" reads "),c.method(c.global("JSON"),S("stringify"),&[v_kept_141.get()])?,S(", not "),c.method(c.global("JSON"),S("stringify"),&[v_expected_135.get()])?,S(".")])])?);
}}
}
Ok(U)
}
// AngryMiaoAm35HidClient_readRate @ 245
fn v_AngryMiaoAm35HidClient_readRate_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeReportRate")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_REPORT_RATE"))?])?)?])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readDebounce @ 248
fn v_AngryMiaoAm35HidClient_readDebounce_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeDebounce")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_SW_DEBOUNCE"))?])?)?])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readFlag @ 251
fn v_AngryMiaoAm35HidClient_readFlag_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_145=Cell::new(U);
store(&v_command_145,arg(args,0));
{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeFlag")?,U,&[c.wait(c.method(this,S("send"),&[v_command_145.get()])?)?])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readSleep @ 254
fn v_AngryMiaoAm35HidClient_readSleep_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeSleep")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_SLEEP_TIME"))?,c.list(&[]),c.obj(&[(S("status"),B(false))])])?)?])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readBlastMode @ 257
fn v_AngryMiaoAm35HidClient_readBlastMode_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeFpsMode")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_FPS_MODE"))?,c.list(&[]),c.obj(&[(S("status"),B(false))])])?)?])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_getDpi @ 260
fn v_AngryMiaoAm35HidClient_getDpi_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_table_149=Cell::new(U);
store(&v_table_149,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeDpi")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_DPI"))?])?)?])?);
if c.truth(B(c.eq(c.get(v_table_149.get(),S("count"))?,D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.get(c.get(this,S("model"))?,S("brand"))?,S(" "),c.get(c.get(this,S("model"))?,S("model"))?,S(" reported no DPI stages.")])])?);}
return Ok(v_table_149.get());
}
Ok(U)
}
// AngryMiaoAm35HidClient_readNv @ 266
fn v_AngryMiaoAm35HidClient_readNv_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_151=Cell::new(U);
store(&v_address_151,arg(args,0));
{

return Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeNvData")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("READ_NV_DATA"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeNvRead")?,U,&[v_address_151.get()])?])?)?,v_address_151.get()])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readMouseLight @ 269
fn v_AngryMiaoAm35HidClient_readMouseLight_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_data_153=Cell::new(U);
let v_light_154=Cell::new(U);
store(&v_data_153,c.wait(c.method(this,S("readNv"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_NV_LIGHT_SETTINGS")?])?)?);
store(&v_light_154,{let left=v_data_153.get();if c.truth(left){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeMouseLight")?,U,&[v_data_153.get()])?}else{left}});
if c.truth(B(!c.truth(v_light_154.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse light settings could not be read.")])?);}
return Ok(v_light_154.get());
}
Ok(U)
}
// AngryMiaoAm35HidClient_readReceiverLight @ 276
fn v_AngryMiaoAm35HidClient_readReceiverLight_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_light_156=Cell::new(U);
store(&v_light_156,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeReceiverLight")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_DONGLE_LIGHT"))?,c.list(&[]),c.obj(&[(S("device"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?),
(S("status"),B(false))])])?)?])?);
if c.truth(B(!c.truth(v_light_156.get()))){return Err(c.new_(c.global("Error"),&[S("The receiver light could not be read.")])?);}
return Ok(v_light_156.get());
}
Ok(U)
}
// AngryMiaoAm35HidClient_readVersion @ 283
fn v_AngryMiaoAm35HidClient_readVersion_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_attempt_159=Cell::new(U);store(&v_attempt_159,D(0.0));'v_loop_158: while c.truth(B(c.cmp(v_attempt_159.get(),D(3.0))<0.0)){c.step()?;'v_loop_158_next: {{

if c.truth(B(c.cmp(v_attempt_159.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"delay")?,U,&[D(80.0)])?)?;}
{let result=match (||->Result<Flow,V>{{
let v_version_160=Cell::new(U);
store(&v_version_160,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeVersion")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_VERSION"))?,c.list(&[D(0.0)]),c.obj(&[(S("device"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?),
(S("status"),B(false))])])?)?])?);
if c.truth(v_version_160.get()){return Ok(Flow::Return(v_version_160.get()));}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_158;},Flow::Continue=>{break 'v_loop_158_next;}}}
}}let _={let old=v_attempt_159.get();let new=c.add(old,D(1.0));store(&v_attempt_159,new);old};}}
return Ok(Null);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readButton @ 296
fn v_AngryMiaoAm35HidClient_readButton_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_162=Cell::new(U);
store(&v_slot_162,arg(args,0));
{
let v_reply_163=Cell::new(U);
store(&v_reply_163,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeButtonAction")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_KEY_REMAP"))?,c.list(&[c.method(this,S("wireKey"),&[v_slot_162.get()])?])])?)?])?);
if c.truth({let left=B(!c.truth(v_reply_163.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_163.get(),S("keyId"))?,c.method(this,S("wireKey"),&[v_slot_162.get()])?))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Button "),v_slot_162.get(),S(" answered for another key.")])])?);}
return Ok(c.get(v_reply_163.get(),S("action"))?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readButtonMappings @ 302
fn v_AngryMiaoAm35HidClient_readButtonMappings_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mappings_165=Cell::new(U);
store(&v_mappings_165,c.obj(&[]));
{'v_loop_166: for elem in c.items(c.get(c.get(this,S("model"))?,S("buttons"))?)?{c.step()?;let v_name_167=Cell::new(U);
let v_slot_168=Cell::new(U);let v_v_169=elem;store(&v_name_167,c.get(v_v_169,S("name"))?);store(&v_slot_168,c.get(v_v_169,S("slot"))?);'v_loop_166_next: {let _={let obj=v_mappings_165.get();let key=v_name_167.get();c.set(obj,key,c.wait(c.method(this,S("readButton"),&[v_slot_168.get()])?)?)?};}}}
return Ok(v_mappings_165.get());
}
Ok(U)
}
// callback @ 317
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_newRate_175=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_REPORT_RATE"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeReportRate")?,U,&[c.val(v_newRate_175)])?])?)
}
// callback @ 317
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readRate"),&[])?)
}
// callback @ 321
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_raw_177=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_SW_DEBOUNCE"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeDebounce")?,U,&[c.val(v_raw_177)])?])?)
}
// callback @ 321
fn v_callback_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDebounce"),&[])?)
}
// callback @ 321
fn v_callback_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_183=Cell::new(U);
let v_b_184=Cell::new(U);
store(&v_a_183,arg(args,0));
store(&v_b_184,arg(args,1));
Ok({let left={let left=B(c.eq(c.get(v_a_183.get(),S("usb"))?,c.get(v_b_184.get(),S("usb"))?));if c.truth(left){B(c.eq(c.get(v_a_183.get(),S("rf"))?,c.get(v_b_184.get(),S("rf"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_a_183.get(),S("bt"))?,c.get(v_b_184.get(),S("bt"))?))}else{left}})
}
// callback @ 324
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_171=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_LOD"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeLiftOff")?,U,&[c.get(c.val(v_change_171),S("liftOff"))?])?])?)
}
// callback @ 324
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeLiftOff")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_LOD"))?])?)?])?)
}
// callback @ 333
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_set_189=caps[0];
let v_value_188=caps[1];


Ok(c.method(this,S("send"),&[c.val(v_set_189),c.list(&[{if c.truth(c.val(v_value_188)){D(1.0)}else{D(0.0)}}])])?)
}
// callback @ 333
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_get_190=caps[0];


Ok(c.method(this,S("readFlag"),&[c.val(v_get_190)])?)
}
// callback @ 339
fn v_callback_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seconds_196=caps[0];
let v_secondsBt_195=caps[1];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_SLEEP_TIME"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeSleep")?,U,&[c.val(v_seconds_196),c.val(v_secondsBt_195)])?])?)
}
// callback @ 339
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.get(c.wait(c.method(this,S("readSleep"),&[])?)?,S("seconds24g"))?)
}
// AngryMiaoAm35HidClient_applySettings @ 310
fn v_AngryMiaoAm35HidClient_applySettings_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_171=c.slot(U);
c.assign(v_change_171,arg(args,0));
{
let v_flags_172=Cell::new(U);
if c.truth({let left=B(!c.eq(c.get(c.val(v_change_171),S("reportRateHz"))?,U));if !c.truth(left){B(!c.eq(c.get(c.val(v_change_171),S("debounceGear"))?,U))}else{left}}){{
let v_rate_173=Cell::new(U);
let v_current_174=Cell::new(U);
let v_newRate_175=c.slot(U);
let v_gear_176=Cell::new(U);
let v_raw_177=c.slot(U);
store(&v_rate_173,c.wait(c.method(this,S("readRate"),&[])?)?);
store(&v_current_174,c.wait(c.method(this,S("readDebounce"),&[])?)?);
c.assign(v_newRate_175,{let left=c.get(c.val(v_change_171),S("reportRateHz"))?;if left.nil(){v_rate_173.get()}else{left}});
store(&v_gear_176,{let left=c.get(c.val(v_change_171),S("debounceGear"))?;if left.nil(){c.call(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"angryMiaoDebounceGear")?,U,&[v_rate_173.get(),c.get(v_current_174.get(),S("usb"))?])?}else{left}});
if c.truth(B(!c.eq(c.get(c.val(v_change_171),S("reportRateHz"))?,U))){{

let _=c.wait(c.method(this,S("write"),&[S("the report rate"),c.func(v_callback_178,false,Some(this),&[v_newRate_175]),c.func(v_callback_179,false,Some(this),&[]),c.val(v_newRate_175)])?)?;
}}
c.assign(v_raw_177,c.call(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"angryMiaoDebounceRaw")?,U,&[c.val(v_newRate_175),v_gear_176.get()])?);
let _=c.wait(c.method(this,S("write"),&[S("debounce"),c.func(v_callback_180,false,Some(this),&[v_raw_177]),c.func(v_callback_181,false,Some(this),&[]),c.val(v_raw_177),c.func(v_callback_182,false,Some(this),&[])])?)?;
}}
if c.truth(B(!c.eq(c.get(c.val(v_change_171),S("liftOff"))?,U))){{

let _=c.wait(c.method(this,S("write"),&[S("lift-off"),c.func(v_callback_185,false,Some(this),&[v_change_171]),c.func(v_callback_186,true,Some(this),&[]),c.get(c.val(v_change_171),S("liftOff"))?])?)?;
}}
store(&v_flags_172,c.list(&[c.list(&[c.get(c.val(v_change_171),S("motionSync"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_MOTION_SYNC"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_MOTION_SYNC"))?,S("motion sync")]),c.list(&[c.get(c.val(v_change_171),S("angleSnapping"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_ANGLE_SNAPPING"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_ANGLE_SNAPPING"))?,S("angle snapping")]),c.list(&[c.get(c.val(v_change_171),S("rippleControl"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_RIPPLE_CONTROL"))?,c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_RIPPLE_CONTROL"))?,S("ripple control")])]));
{'v_loop_187: for elem in c.items(v_flags_172.get())?{c.step()?;let v_value_188=c.slot(U);
let v_set_189=c.slot(U);
let v_get_190=c.slot(U);
let v_what_191=Cell::new(U);let v_v_192=elem;c.assign(v_value_188,c.get(v_v_192,D(0.0))?);c.assign(v_set_189,c.get(v_v_192,D(1.0))?);c.assign(v_get_190,c.get(v_v_192,D(2.0))?);store(&v_what_191,c.get(v_v_192,D(3.0))?);'v_loop_187_next: {{

if c.truth(B(!c.eq(c.val(v_value_188),U))){let _=c.wait(c.method(this,S("write"),&[v_what_191.get(),c.func(v_callback_193,false,Some(this),&[v_set_189,v_value_188]),c.func(v_callback_194,false,Some(this),&[v_get_190]),c.val(v_value_188)])?)?;}
}}}}
if c.truth(B(!c.eq(c.get(c.val(v_change_171),S("sleepSeconds"))?,U))){{
let v_secondsBt_195=c.slot(U);
let v_seconds_196=c.slot(U);
let v_v_197=c.wait(c.method(this,S("readSleep"),&[])?)?;c.assign(v_secondsBt_195,c.get(v_v_197,S("secondsBt"))?);
c.assign(v_seconds_196,c.get(c.val(v_change_171),S("sleepSeconds"))?);
let _=c.wait(c.method(this,S("write"),&[S("the sleep timer"),c.func(v_callback_198,false,Some(this),&[v_seconds_196,v_secondsBt_195]),c.func(v_callback_199,true,Some(this),&[]),c.val(v_seconds_196)])?)?;
}}
}
Ok(U)
}
// callback @ 343
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_201=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_FPS_MODE"))?,c.list(&[{if c.truth(c.val(v_enabled_201)){D(1.0)}else{D(0.0)}}])])?)
}
// callback @ 343
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readBlastMode"),&[])?)
}
// AngryMiaoAm35HidClient_writeBlastMode @ 342
fn v_AngryMiaoAm35HidClient_writeBlastMode_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_201=c.slot(U);
c.assign(v_enabled_201,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[S("Blast Mode"),c.func(v_callback_202,false,Some(this),&[v_enabled_201]),c.func(v_callback_203,false,Some(this),&[]),c.val(v_enabled_201)])?)?;
return Ok(c.val(v_enabled_201));
}
Ok(U)
}
// AngryMiaoAm35HidClient_writeDpiStage @ 347
fn v_AngryMiaoAm35HidClient_writeDpiStage_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_205=Cell::new(U);
let v_y_206=Cell::new(U);
let v_index_207=Cell::new(U);
store(&v_x_205,arg(args,0));
store(&v_y_206,arg(args,1));
store(&v_index_207,arg(args,2));
{
let v_count_208=Cell::new(U);
let v_activeIndex_209=Cell::new(U);
let v_target_210=Cell::new(U);
let v_kept_211=Cell::new(U);
let v_v_212=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_count_208,c.get(v_v_212,S("count"))?);store(&v_activeIndex_209,c.get(v_v_212,S("activeIndex"))?);
store(&v_target_210,{if c.truth({let left=B(c.cmp(v_index_207.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_index_207.get(),v_count_208.get())<0.0)}else{left}}){v_index_207.get()}else{v_activeIndex_209.get()}});
let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_DPI"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeDpiStage")?,U,&[v_target_210.get(),v_x_205.get(),v_y_206.get()])?])?)?;
if c.truth(B(c.eq(v_target_210.get(),v_activeIndex_209.get()))){let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_CURRENT_DPI_STAGE"))?,c.list(&[v_target_210.get()])])?)?;}
store(&v_kept_211,c.get(c.get(c.wait(c.method(this,S("getDpi"),&[])?)?,S("stages"))?,v_target_210.get())?);
if c.truth({let left=B(!c.eq('v_opt_213: {c.get({let optional=v_kept_211.get();if optional.nil(){break 'v_opt_213 U;}optional},S("x"))?},v_x_205.get()));if !c.truth(left){B(!c.eq('v_opt_214: {c.get({let optional=v_kept_211.get();if optional.nil(){break 'v_opt_214 U;}optional},S("y"))?},v_y_206.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the change: stage "),c.add(v_target_210.get(),D(1.0)),S(" reads "),'v_opt_215: {c.get({let optional=v_kept_211.get();if optional.nil(){break 'v_opt_215 U;}optional},S("x"))?},S("x"),'v_opt_216: {c.get({let optional=v_kept_211.get();if optional.nil(){break 'v_opt_216 U;}optional},S("y"))?},S(", not "),v_x_205.get(),S("x"),v_y_206.get(),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 361
fn v_callback_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_220=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_CURRENT_DPI_STAGE"))?,c.list(&[c.val(v_target_220)])])?)
}
// callback @ 361
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.get(c.wait(c.method(this,S("getDpi"),&[])?)?,S("activeIndex"))?)
}
// AngryMiaoAm35HidClient_writeActiveDpiStage @ 358
fn v_AngryMiaoAm35HidClient_writeActiveDpiStage_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_218=Cell::new(U);
store(&v_index_218,arg(args,0));
{
let v_count_219=Cell::new(U);
let v_target_220=c.slot(U);
let v_v_221=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_count_219,c.get(v_v_221,S("count"))?);
c.assign(v_target_220,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[v_index_218.get(),D(c.num(v_count_219.get())-c.num(D(1.0)))])?])?);
let _=c.wait(c.method(this,S("write"),&[S("the active DPI stage"),c.func(v_callback_222,false,Some(this),&[v_target_220]),c.func(v_callback_223,true,Some(this),&[]),c.val(v_target_220)])?)?;
return Ok(c.val(v_target_220));
}
Ok(U)
}
// AngryMiaoAm35HidClient_writeDpiStageCount @ 365
fn v_AngryMiaoAm35HidClient_writeDpiStageCount_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_225=Cell::new(U);
store(&v_count_225,arg(args,0));
{
let v_activeIndex_226=Cell::new(U);
let v_kept_227=Cell::new(U);
let v_v_228=c.wait(c.method(this,S("getDpi"),&[])?)?;store(&v_activeIndex_226,c.get(v_v_228,S("activeIndex"))?);
let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_DPI_LOOP_RANGE"))?,c.list(&[v_count_225.get()])])?)?;
let _=c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_CURRENT_DPI_STAGE"))?,c.list(&[c.method(c.global("Math"),S("min"),&[v_activeIndex_226.get(),D(c.num(v_count_225.get())-c.num(D(1.0)))])?])])?)?;
store(&v_kept_227,c.get(c.wait(c.method(this,S("getDpi"),&[])?)?,S("count"))?);
if c.truth(B(!c.eq(v_kept_227.get(),v_count_225.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not keep the change: it reports "),v_kept_227.get(),S(" DPI stages, not "),v_count_225.get(),S(".")])])?);}
return Ok(v_count_225.get());
}
Ok(U)
}
// callback @ 376
fn v_callback_235(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_230=caps[0];
let v_b_236=Cell::new(U);
store(&v_b_236,arg(args,0));
Ok(B(c.eq(c.get(v_b_236.get(),S("name"))?,c.val(v_button_230))))
}
// callback @ 383
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_234=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_KEY_REMAP"))?,c.val(v_command_234)])?)
}
// callback @ 383
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_232=caps[0];


Ok(c.method(this,S("readButton"),&[c.get(c.val(v_target_232),S("slot"))?])?)
}
// AngryMiaoAm35HidClient_writeButtonMapping @ 375
fn v_AngryMiaoAm35HidClient_writeButtonMapping_229(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_230=c.slot(U);
let v_action_231=Cell::new(U);
c.assign(v_button_230,arg(args,0));
store(&v_action_231,arg(args,1));
{
let v_target_232=c.slot(U);
let v_label_233=Cell::new(U);
let v_command_234=c.slot(U);
c.assign(v_target_232,c.method(c.get(c.get(this,S("model"))?,S("buttons"))?,S("find"),&[c.func(v_callback_235,false,Some(this),&[v_button_230])])?);
if c.truth(B(!c.truth(c.val(v_target_232)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button \""),c.val(v_button_230),S("\".")])])?);}
store(&v_label_233,{if c.truth(B(c.eq(c.val(v_button_230),S("Left")))){S("Left Click")}else{v_action_231.get()}});
c.assign(v_command_234,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeButtonAction")?,U,&[c.method(this,S("wireKey"),&[c.get(c.val(v_target_232),S("slot"))?])?,v_label_233.get()])?);
if c.truth(B(!c.truth(c.val(v_command_234)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported button action \""),v_action_231.get(),S("\".")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.concat(&[S("button "),c.val(v_button_230),S("")]),c.func(v_callback_237,false,Some(this),&[v_command_234]),c.func(v_callback_238,false,Some(this),&[v_target_232]),v_label_233.get()])?)?;
}
Ok(U)
}
// callback @ 386
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_240=caps[0];


Ok({if c.truth(B(c.eq(c.get(c.val(v_lighting_240),S("zone"))?,S("Receiver")))){c.method(this,S("writeReceiverLight"),&[c.val(v_lighting_240)])?}else{c.method(this,S("writeMouseLight"),&[c.val(v_lighting_240)])?}})
}
// AngryMiaoAm35HidClient_setLighting @ 385
fn v_AngryMiaoAm35HidClient_setLighting_239(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_240=c.slot(U);
c.assign(v_lighting_240,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_241,false,Some(this),&[v_lighting_240])])?);
}
Ok(U)
}
// callback @ 399
fn v_callback_246(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_244=caps[0];
let v_enabled_245=caps[1];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_LIGHT_SETTINGS"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeMouseLight")?,U,&[{let v_obj_247=c.obj(&[]);c.copy(v_obj_247,c.val(v_current_244))?;
c.set(v_obj_247,S("enabled"),c.val(v_enabled_245))?;v_obj_247}])?,c.obj(&[(S("reply"),B(!c.truth(c.get(this,S("useFeature"))?)))])])?)
}
// callback @ 399
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.get(c.wait(c.method(this,S("readMouseLight"),&[])?)?,S("enabled"))?)
}
// AngryMiaoAm35HidClient_writeMouseLight @ 392
fn v_AngryMiaoAm35HidClient_writeMouseLight_242(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_243=Cell::new(U);
store(&v_lighting_243,arg(args,0));
{
let v_current_244=c.slot(U);
let v_enabled_245=c.slot(U);
c.assign(v_current_244,c.wait(c.method(this,S("readMouseLight"),&[])?)?);
c.assign(v_enabled_245,B(!c.eq(c.get(v_lighting_243.get(),S("mode"))?,S("Off"))));
if c.truth({let left=c.val(v_enabled_245);if c.truth(left){B(!c.eq(c.get(v_lighting_243.get(),S("mode"))?,c.get(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"MOUSE_EFFECT_MODE")?,c.get(c.val(v_current_244),S("effect"))?)?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("OpenMouse can only turn this light on or off; change its effect in the Angry Miao app.")])?);
}}
let _=c.wait(c.method(this,S("write"),&[S("the mouse light"),c.func(v_callback_246,false,Some(this),&[v_current_244,v_enabled_245]),c.func(v_callback_248,true,Some(this),&[]),c.val(v_enabled_245)])?)?;
return Ok(c.method(this,S("mouseLighting"),&[{let v_obj_249=c.obj(&[]);c.copy(v_obj_249,c.val(v_current_244))?;
c.set(v_obj_249,S("enabled"),c.val(v_enabled_245))?;v_obj_249},c.wait(c.method(this,S("readMouseColor"),&[])?)?])?);
}
Ok(U)
}
// callback @ 413
fn v_callback_258(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_256=caps[0];


Ok(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("SET_DONGLE_LIGHT"))?,c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35EncodeReceiverLight")?,U,&[c.val(v_next_256)])?,c.obj(&[(S("device"),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_LOCAL_DEVICE")?),
(S("reply"),B(false))])])?)
}
// callback @ 413
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readReceiverLight"),&[])?)
}
// callback @ 413
fn v_callback_260(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_261=Cell::new(U);
let v_b_262=Cell::new(U);
store(&v_a_261,arg(args,0));
store(&v_b_262,arg(args,1));
Ok({let left={let left=B(c.eq(c.get(v_a_261.get(),S("enabled"))?,c.get(v_b_262.get(),S("enabled"))?));if c.truth(left){B(c.eq(c.get(v_a_261.get(),S("effect"))?,c.get(v_b_262.get(),S("effect"))?))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_a_261.get(),S("hues"))?,D(0.0))?,c.get(c.get(v_b_262.get(),S("hues"))?,D(0.0))?))}else{left}})
}
// AngryMiaoAm35HidClient_writeReceiverLight @ 402
fn v_AngryMiaoAm35HidClient_writeReceiverLight_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_251=Cell::new(U);
store(&v_lighting_251,arg(args,0));
{
let v_current_252=Cell::new(U);
let v_enabled_253=Cell::new(U);
let v_effect_254=Cell::new(U);
let v_hue_255=Cell::new(U);
let v_next_256=c.slot(U);
if c.truth(B(!c.truth(c.get(this,S("isReceiver"))?))){return Err(c.new_(c.global("Error"),&[S("The receiver light needs the 2.4 GHz receiver.")])?);}
store(&v_current_252,c.wait(c.method(this,S("readReceiverLight"),&[])?)?);
store(&v_enabled_253,B(!c.eq(c.get(v_lighting_251.get(),S("mode"))?,S("Off"))));
store(&v_effect_254,{if c.truth(B(c.eq(c.get(v_lighting_251.get(),S("mode"))?,S("Breathing single")))){D(2.0)}else{{if c.truth(B(c.eq(c.get(v_lighting_251.get(),S("mode"))?,S("Static")))){D(1.0)}else{c.get(v_current_252.get(),S("effect"))?}}}});
if c.truth({let left=v_enabled_253.get();if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"RECEIVER_MODES")?,S("includes"),&[c.get(v_lighting_251.get(),S("mode"))?])?))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported receiver light effect: "),c.get(v_lighting_251.get(),S("mode"))?,S(".")])])?);}
store(&v_hue_255,{if c.truth(c.get(v_lighting_251.get(),S("color"))?){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35HueFromColor")?,U,&[c.get(v_lighting_251.get(),S("color"))?])?}else{c.get(c.get(v_current_252.get(),S("hues"))?,D(0.0))?}});
c.assign(v_next_256,{let v_obj_257=c.obj(&[]);c.copy(v_obj_257,v_current_252.get())?;
c.set(v_obj_257,S("enabled"),v_enabled_253.get())?;
c.set(v_obj_257,S("effect"),v_effect_254.get())?;
c.set(v_obj_257,S("hues"),c.list(&[v_hue_255.get(),c.get(c.get(v_current_252.get(),S("hues"))?,D(1.0))?,c.get(c.get(v_current_252.get(),S("hues"))?,D(2.0))?]))?;v_obj_257});
let _=c.wait(c.method(this,S("write"),&[S("the receiver light"),c.func(v_callback_258,false,Some(this),&[v_next_256]),c.func(v_callback_259,false,Some(this),&[]),c.val(v_next_256),c.func(v_callback_260,false,Some(this),&[])])?)?;
return Ok(c.method(this,S("receiverLighting"),&[c.val(v_next_256)])?);
}
Ok(U)
}
// AngryMiaoAm35HidClient_readMouseColor @ 417
fn v_AngryMiaoAm35HidClient_readMouseColor_263(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{
let v_data_264=Cell::new(U);
store(&v_data_264,c.wait(c.method(this,S("readNv"),&[c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_NV_LIGHT_COLOR")?])?)?);
return Ok(Flow::Return({let left=v_data_264.get();if c.truth(left){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeStoredColor")?,U,&[v_data_264.get()])?}else{left}}));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AngryMiaoAm35HidClient_mouseLighting @ 426
fn v_AngryMiaoAm35HidClient_mouseLighting_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_266=Cell::new(U);
let v_color_267=Cell::new(U);
store(&v_light_266,arg(args,0));
store(&v_color_267,arg(args,1));
{
let v_effect_268=Cell::new(U);
store(&v_effect_268,c.get(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"MOUSE_EFFECT_MODE")?,c.get(v_light_266.get(),S("effect"))?)?);
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&[S("Off"),v_effect_268.get()])),
(S("mode"),{if c.truth(c.get(v_light_266.get(),S("enabled"))?){v_effect_268.get()}else{S("Off")}}),
(S("color"),v_color_267.get()),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]));
}
Ok(U)
}
// AngryMiaoAm35HidClient_receiverLighting @ 441
fn v_AngryMiaoAm35HidClient_receiverLighting_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_light_270=Cell::new(U);
store(&v_light_270,arg(args,0));
{
let v_effect_271=Cell::new(U);
store(&v_effect_271,{if c.truth(B(c.eq(c.get(v_light_270.get(),S("effect"))?,D(1.0)))){S("Static")}else{{if c.truth(B(c.eq(c.get(v_light_270.get(),S("effect"))?,D(2.0)))){S("Breathing single")}else{Null}}}});
return Ok(c.obj(&[(S("zone"),S("Receiver")),
(S("modes"),c.list(&{let mut v_v_272=Vec::new();v_v_272.push(S("Off"));v_v_272.extend(c.items(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"RECEIVER_MODES")?)?);v_v_272})),
(S("mode"),{if c.truth(c.get(v_light_270.get(),S("enabled"))?){v_effect_271.get()}else{S("Off")}}),
(S("color"),c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35ColorFromHue")?,U,&[c.get(c.get(v_light_270.get(),S("hues"))?,D(0.0))?])?),
(S("color2"),Null),
(S("colorModes"),c.list(&{let mut v_v_273=Vec::new();v_v_273.extend(c.items(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"RECEIVER_MODES")?)?);v_v_273})),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]));
}
Ok(U)
}
// callback @ 460
fn v_callback_281(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_d_282=Cell::new(U);
store(&v_d_282,arg(args,0));
Ok({let left=v_d_282.get();if c.truth(left){c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeStoredColor")?,U,&[v_d_282.get()])?}else{left}})
}
// callback @ 460
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// AngryMiaoAm35HidClient_stageColors @ 457
fn v_AngryMiaoAm35HidClient_stageColors_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_275=Cell::new(U);
store(&v_table_275,arg(args,0));
{
let v_colors_276=Cell::new(U);
store(&v_colors_276,c.list(&[]));
{let v_i_278=Cell::new(U);store(&v_i_278,D(0.0));'v_loop_277: while c.truth(B(c.cmp(v_i_278.get(),c.get(v_table_275.get(),S("count"))?)<0.0)){c.step()?;'v_loop_277_next: {{
let v_color_279=Cell::new(U);
store(&v_color_279,{let left='v_opt_280: {c.get({let optional=c.get(c.get(v_table_275.get(),S("stages"))?,v_i_278.get())?;if optional.nil(){break 'v_opt_280 U;}optional},S("color"))?};if left.nil(){c.wait(c.method(c.method(this,S("readNv"),&[c.add(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_NV_DPI_COLOR")?,v_i_278.get())])?,S("then"),&[c.func(v_callback_281,false,Some(this),&[]),c.func(v_callback_283,false,Some(this),&[])])?)?}else{left}});
if c.truth(B(!c.truth(v_color_279.get()))){return Ok(Null);}
let _=c.method(v_colors_276.get(),S("push"),&[v_color_279.get()])?;
}}let _={let old=v_i_278.get();let new=c.add(old,D(1.0));store(&v_i_278,new);old};}}
return Ok(v_colors_276.get());
}
Ok(U)
}
// callback @ 468
fn v_callback_286(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readStatusNow"),&[])?)
}
// AngryMiaoAm35HidClient_readStatus @ 467
fn v_AngryMiaoAm35HidClient_readStatus_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_285=Cell::new(U);
store(&v_status_285,c.wait(c.method(this,S("exclusive"),&[c.func(v_callback_286,false,Some(this),&[])])?)?);
return Ok({if c.truth(c.get(this,S("writable"))?){v_status_285.get()}else{c.call(c.load("m_drivers_angry_miao_am35_hid",super::m_drivers_angry_miao_am35_hid::init,"readOnlyStatus")?,U,&[v_status_285.get()])?}});
}
Ok(U)
}
// callback @ 473
fn v_callback_310(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_311=Cell::new(U);
store(&v_read_311,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_311.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 484
fn v_callback_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("connectReceiver"),&[])?)
}
// callback @ 485
fn v_callback_315(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("getDpi"),&[])?)
}
// callback @ 496
fn v_callback_316(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeBattery")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_BATTERY"))?])?)?])?)
}
// callback @ 497
fn v_callback_317(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readRate"),&[])?)
}
// callback @ 498
fn v_callback_318(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readDebounce"),&[])?)
}
// callback @ 499
fn v_callback_319(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"am35DecodeLiftOff")?,U,&[c.wait(c.method(this,S("send"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_LOD"))?])?)?])?)
}
// callback @ 500
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_MOTION_SYNC"))?])?)
}
// callback @ 501
fn v_callback_321(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_ANGLE_SNAPPING"))?])?)
}
// callback @ 502
fn v_callback_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlag"),&[c.get(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM35_CMD")?,S("GET_RIPPLE_CONTROL"))?])?)
}
// callback @ 503
fn v_callback_323(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readSleep"),&[])?)
}
// callback @ 504
fn v_callback_324(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readBlastMode"),&[])?)
}
// callback @ 505
fn v_callback_325(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readMouseLight"),&[])?)
}
// callback @ 508
fn v_callback_326(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readButtonMappings"),&[])?)
}
// callback @ 509
fn v_callback_327(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readReceiverLight"),&[])?)
}
// callback @ 537
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_332=Cell::new(U);
store(&v_stage_332,arg(args,0));
Ok(c.get(v_stage_332.get(),S("x"))?)
}
// AngryMiaoAm35HidClient_readStatusNow @ 471
fn v_AngryMiaoAm35HidClient_readStatusNow_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_optional_288=Cell::new(U);
let v_dpi_289=Cell::new(U);
let v_battery_290=Cell::new(U);
let v_rate_291=Cell::new(U);
let v_debounce_292=Cell::new(U);
let v_liftOff_293=Cell::new(U);
let v_motionSync_294=Cell::new(U);
let v_angleSnapping_295=Cell::new(U);
let v_rippleControl_296=Cell::new(U);
let v_sleep_297=Cell::new(U);
let v_blastMode_298=Cell::new(U);
let v_mouseLight_299=Cell::new(U);
let v_mouseColor_300=Cell::new(U);
let v_colors_301=Cell::new(U);
let v_buttonMappings_302=Cell::new(U);
let v_receiverLight_303=Cell::new(U);
let v_version_304=Cell::new(U);
let v_model_305=Cell::new(U);
let v_name_306=Cell::new(U);
let v_active_307=Cell::new(U);
let v_lighting_308=Cell::new(U);
let v_receiverLighting_309=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_optional_288,c.func(v_callback_310,true,Some(this),&[]));
store(&v_dpi_289,U);
if c.truth(c.get(this,S("isReceiver"))?){{
let v_linked_312=Cell::new(U);
let v_table_313=Cell::new(U);
store(&v_linked_312,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_314,false,Some(this),&[])])?)?);
store(&v_table_313,{if c.truth(v_linked_312.get()){c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_315,false,Some(this),&[])])?)?}else{Null}});
if c.truth(B(!c.truth(v_table_313.get()))){{

let _={let obj=this;let key=S("remoteDevice");c.set(obj,key,Null)?};
return Ok(c.method(this,S("receiverOnlyStatus"),&[])?);
}}
let _={store(&v_dpi_289,v_table_313.get())};
}}else{{

let _={store(&v_dpi_289,c.wait(c.method(this,S("getDpi"),&[])?)?)};
}}
store(&v_battery_290,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_316,true,Some(this),&[])])?)?);
store(&v_rate_291,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_317,false,Some(this),&[])])?)?);
store(&v_debounce_292,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_318,false,Some(this),&[])])?)?);
store(&v_liftOff_293,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_319,true,Some(this),&[])])?)?);
store(&v_motionSync_294,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_320,false,Some(this),&[])])?)?);
store(&v_angleSnapping_295,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_321,false,Some(this),&[])])?)?);
store(&v_rippleControl_296,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_322,false,Some(this),&[])])?)?);
store(&v_sleep_297,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_323,false,Some(this),&[])])?)?);
store(&v_blastMode_298,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_324,false,Some(this),&[])])?)?);
store(&v_mouseLight_299,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_325,false,Some(this),&[])])?)?);
store(&v_mouseColor_300,{if c.truth(v_mouseLight_299.get()){c.wait(c.method(this,S("readMouseColor"),&[])?)?}else{Null}});
store(&v_colors_301,c.wait(c.method(this,S("stageColors"),&[v_dpi_289.get()])?)?);
store(&v_buttonMappings_302,c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_326,false,Some(this),&[])])?)?);
store(&v_receiverLight_303,{if c.truth(c.get(this,S("isReceiver"))?){c.wait(c.call(v_optional_288.get(),U,&[c.func(v_callback_327,false,Some(this),&[])])?)?}else{Null}});
store(&v_version_304,c.wait(c.method(this,S("readVersion"),&[])?)?);
store(&v_model_305,c.get(this,S("model"))?);
store(&v_name_306,c.concat(&[S(""),c.get(v_model_305.get(),S("brand"))?,S(" "),c.get(v_model_305.get(),S("model"))?,S("")]));
store(&v_active_307,{let left=c.get(c.get(v_dpi_289.get(),S("stages"))?,c.method(c.global("Math"),S("min"),&[c.get(v_dpi_289.get(),S("activeIndex"))?,D(c.num(c.get(v_dpi_289.get(),S("count"))?)-c.num(D(1.0)))])?)?;if left.nil(){c.get(c.get(v_dpi_289.get(),S("stages"))?,D(0.0))?}else{left}});
store(&v_lighting_308,{if c.truth(v_mouseLight_299.get()){c.method(this,S("mouseLighting"),&[v_mouseLight_299.get(),v_mouseColor_300.get()])?}else{U}});
store(&v_receiverLighting_309,{if c.truth(v_receiverLight_303.get()){c.method(this,S("receiverLighting"),&[v_receiverLight_303.get()])?}else{U}});
return Ok({let v_obj_328=c.obj(&[]);c.set(v_obj_328,S("brand"),c.get(v_model_305.get(),S("brand"))?)?;
c.set(v_obj_328,S("name"),v_name_306.get())?;
c.set(v_obj_328,S("ui"),c.obj(&[(S("family"),S("angry-miao")),
(S("settingsReady"),B(true)),
(S("defaultDisplayName"),v_name_306.get()),
(S("hideAdvancedLighting"),B(true)),
(S("separateLightingZones"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(v_model_305.get(),S("maxDpiStages"))?),
(S("minDpi"),c.get(v_model_305.get(),S("minDpi"))?),
(S("maxDpi"),c.get(v_model_305.get(),S("maxDpi"))?),
(S("stepDpi"),c.get(v_model_305.get(),S("dpiStep"))?),
(S("countEditable"),B(true))])),
(S("statusNote"),S("OpenMouse follows the Angry Miao app for this mouse but has not been tested on one yet. If a setting misbehaves, run Hardware test and share the log."))]))?;
c.set(v_obj_328,S("dpi"),{let left='v_opt_329: {c.get({let optional=v_active_307.get();if optional.nil(){break 'v_opt_329 U;}optional},S("x"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_328,S("dpiY"),{let left='v_opt_330: {c.get({let optional=v_active_307.get();if optional.nil(){break 'v_opt_330 U;}optional},S("y"))?};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_328,S("supportsSeparateDpiAxes"),B(true))?;
c.set(v_obj_328,S("dpiStages"),c.method(c.method(c.get(v_dpi_289.get(),S("stages"))?,S("slice"),&[D(0.0),c.get(v_dpi_289.get(),S("count"))?])?,S("map"),&[c.func(v_callback_331,false,Some(this),&[])])?)?;
c.copy(v_obj_328,{if c.truth(v_colors_301.get()){c.obj(&[(S("dpiStageColors"),v_colors_301.get())])}else{c.obj(&[])}})?;
c.set(v_obj_328,S("activeDpiStage"),c.method(c.global("Math"),S("min"),&[c.get(v_dpi_289.get(),S("activeIndex"))?,D(c.num(c.get(v_dpi_289.get(),S("count"))?)-c.num(D(1.0)))])?)?;
c.set(v_obj_328,S("pollingRateHz"),{let left=v_rate_291.get();if !c.truth(left){D(1000.0)}else{left}})?;
c.set(v_obj_328,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_328,S("connectionType"),{if c.truth(c.get(this,S("isReceiver"))?){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_328,S("connectionDetail"),{if c.truth(c.get(this,S("isReceiver"))?){S("2.4 GHz")}else{S("USB")}})?;
c.set(v_obj_328,S("liftOffDistance"),v_liftOff_293.get())?;
c.set(v_obj_328,S("angleSnapping"),v_angleSnapping_295.get())?;
c.set(v_obj_328,S("debounceMs"),{if c.truth(v_debounce_292.get()){c.get(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"ANGRY_MIAO_DEBOUNCE_GEARS_MS")?,c.call(c.load("m_angry_miao_shared",super::m_angry_miao_shared::init,"angryMiaoDebounceGear")?,U,&[{let left=v_rate_291.get();if !c.truth(left){D(1000.0)}else{left}},c.get(v_debounce_292.get(),S("usb"))?])?)?}else{Null}})?;
c.set(v_obj_328,S("rippleControl"),v_rippleControl_296.get())?;
c.copy(v_obj_328,{if c.truth(B(!c.eq(v_motionSync_294.get(),Null))){c.obj(&[(S("motionSync"),v_motionSync_294.get())])}else{c.obj(&[])}})?;
c.set(v_obj_328,S("sleepTimeout"),{if c.truth(v_sleep_297.get()){c.get(v_sleep_297.get(),S("seconds24g"))?}else{Null}})?;
c.set(v_obj_328,S("activeProfile"),Null)?;
c.set(v_obj_328,S("firmware"),{if c.truth(v_version_304.get()){c.list(&[c.concat(&[S(""),{if c.truth(c.get(this,S("isReceiver"))?){S("Receiver")}else{S("Mouse")}},S(" firmware "),v_version_304.get(),S("")])])}else{c.list(&[])}})?;
c.set(v_obj_328,S("batteryPercent"),{let left='v_opt_333: {c.get({let optional=v_battery_290.get();if optional.nil(){break 'v_opt_333 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_328,S("batteryState"),{if c.truth(B(c.loose('v_opt_334: {c.get({let optional=v_battery_290.get();if optional.nil(){break 'v_opt_334 U;}optional},S("percent"))?},Null))){S("Unknown")}else{{if c.truth(c.get(v_battery_290.get(),S("charging"))?){S("Charging")}else{S("Discharging")}}}})?;
c.copy(v_obj_328,{if c.truth(v_lighting_308.get()){c.obj(&[(S("lighting"),v_lighting_308.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_328,{if c.truth(v_receiverLighting_309.get()){c.obj(&[(S("lightingZones"),c.list(&{let mut v_v_335=Vec::new();v_v_335.extend(c.items({if c.truth(v_lighting_308.get()){c.list(&[v_lighting_308.get()])}else{c.list(&[])}})?);v_v_335.push(v_receiverLighting_309.get());v_v_335}))])}else{c.obj(&[])}})?;
c.copy(v_obj_328,{if c.truth(B(!c.eq(v_blastMode_298.get(),Null))){c.obj(&[(S("turboMode"),v_blastMode_298.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_328,{if c.truth(v_buttonMappings_302.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_302.get()),
(S("buttonOptions"),c.method(this,S("getButtonOptions"),&[])?),
(S("defaultButtonMappings"),{let v_obj_336=c.obj(&[]);c.copy(v_obj_336,c.get(v_model_305.get(),S("defaultButtonMappings"))?)?;v_obj_336}),
(S("fixedButtons"),c.list(&[S("Left")]))])}else{c.obj(&[])}})?;v_obj_328});
}
Ok(U)
}
// AngryMiaoAm35HidClient_receiverOnlyStatus @ 566
fn v_AngryMiaoAm35HidClient_receiverOnlyStatus_337(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiverLight_338=Cell::new(U);
let v_version_339=Cell::new(U);
let v_name_340=Cell::new(U);
store(&v_receiverLight_338,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_receiverLight_338,c.wait(c.method(this,S("readReceiverLight"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_version_339,c.wait(c.method(this,S("readVersion"),&[])?)?);
store(&v_name_340,c.concat(&[S(""),c.get(c.get(this,S("model"))?,S("brand"))?,S(" Receiver")]));
return Ok({let v_obj_341=c.obj(&[]);c.set(v_obj_341,S("brand"),c.get(c.get(this,S("model"))?,S("brand"))?)?;
c.set(v_obj_341,S("name"),v_name_340.get())?;
c.set(v_obj_341,S("ui"),c.obj(&[(S("family"),S("angry-miao")),
(S("settingsReady"),B(false)),
(S("receiverOnly"),B(true)),
(S("defaultDisplayName"),v_name_340.get()),
(S("hideAdvancedLighting"),B(true)),
(S("separateLightingZones"),B(true)),
(S("statusNote"),S("The receiver is connected, but the mouse is not answering. Wake it, or switch it to 2.4 GHz."))]))?;
c.set(v_obj_341,S("batteryPercent"),Null)?;
c.set(v_obj_341,S("batteryState"),S("Unknown"))?;
c.set(v_obj_341,S("dpi"),D(0.0))?;
c.set(v_obj_341,S("pollingRateHz"),D(0.0))?;
c.set(v_obj_341,S("activeProfile"),Null)?;
c.set(v_obj_341,S("liftOffDistance"),Null)?;
c.set(v_obj_341,S("connectionType"),S("Wireless"))?;
c.set(v_obj_341,S("connectionDetail"),S("2.4 GHz"))?;
c.set(v_obj_341,S("firmware"),{if c.truth(v_version_339.get()){c.list(&[c.concat(&[S("Receiver firmware "),v_version_339.get(),S("")])])}else{c.list(&[])}})?;
c.copy(v_obj_341,{if c.truth(v_receiverLight_338.get()){c.obj(&[(S("lightingZones"),c.list(&[c.method(this,S("receiverLighting"),&[v_receiverLight_338.get()])?]))])}else{c.obj(&[])}})?;v_obj_341});
}
Ok(U)
}
// AngryMiaoAm35HidClient_fields @ 0
fn v_AngryMiaoAm35HidClient_fields_342(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("writable");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("product");c.set(obj,key,U)?};
let _={let obj=this;let key=S("isReceiver");c.set(obj,key,U)?};
let _={let obj=this;let key=S("remoteDevice");c.set(obj,key,Null)?};
}
Ok(U)
}
// AngryMiaoAm30R2HidClient_model @ 602
fn v_AngryMiaoAm30R2HidClient_model_343(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"ANGRY_MIAO_INFINITY_100R2_MODEL")?);
}
Ok(U)
}
// AngryMiaoAm30R2HidClient_wireKey @ 605
fn v_AngryMiaoAm30R2HidClient_wireKey_344(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_345=Cell::new(U);
store(&v_slot_345,arg(args,0));
{

return Ok(c.add(v_slot_345.get(),c.load("m_angry_miao_am35",super::m_angry_miao_am35::init,"AM30R2_KEY_OFFSET")?));
}
Ok(U)
}
