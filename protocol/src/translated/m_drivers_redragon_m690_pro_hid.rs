// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/redragon/m690-pro-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_redragon_m690_pro_hid","hasVendorReports",c.func(v_hasVendorReports_1,false,None,&[]));
c.define("m_drivers_redragon_m690_pro_hid","toHexColor",c.func(v_toHexColor_9,false,None,&[]));
c.define("m_drivers_redragon_m690_pro_hid","parseColor",c.func(v_parseColor_16,false,None,&[]));
c.define("m_drivers_redragon_m690_pro_hid","sameBytes",c.func(v_sameBytes_19,false,None,&[]));
c.define("m_drivers_redragon_m690_pro_hid","COMMAND_DELAY_MS",D(60.0));
c.define("m_drivers_redragon_m690_pro_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_redragon_m690_pro_hid","READ_RETRY_DELAY_MS",D(150.0));
c.define("m_drivers_redragon_m690_pro_hid","BLOCK_WRITE_SETTLE_MS",D(200.0));
c.define("m_drivers_redragon_m690_pro_hid","MODE_STATIC",S("Static"));
c.define("m_drivers_redragon_m690_pro_hid","MODE_WAVE",S("Wave"));
c.define("m_drivers_redragon_m690_pro_hid","MODE_BREATHING",S("Breathing random"));
c.define("m_drivers_redragon_m690_pro_hid","MODE_OFF",S("Off"));
c.define("m_drivers_redragon_m690_pro_hid","LIGHTING_MODES",c.list(&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_STATIC")?,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_WAVE")?,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_BREATHING")?,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_OFF")?]));
c.define("m_drivers_redragon_m690_pro_hid","BRIGHTNESS_PERCENT",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_redragon_m690_pro_hid","SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0)]));
c.define("m_drivers_redragon_m690_pro_hid","DEFAULT_SPEED",D(3.0));
c.define("m_drivers_redragon_m690_pro_hid","DEFAULT_BRIGHTNESS",D(50.0));
c.define("m_drivers_redragon_m690_pro_hid","LIGHTING_EFFECT_FOR_MODE",c.obj(&[(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_STATIC")?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?),
(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_OFF")?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?),
(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_WAVE")?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STREAMING")?),
(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_BREATHING")?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_BREATHING")?)]));
c.define("m_drivers_redragon_m690_pro_hid","sleep",c.func(v_callback_25,false,Some(this),&[]));
c.define("m_drivers_redragon_m690_pro_hid","NotM690ProError",{let class=c.class("NotM690ProError",c.global("Error"),U,c.func(v_NotM690ProError_constructor_29,false,None,&[]),&[]);class});
c.define("m_drivers_redragon_m690_pro_hid","KILONOVA_LIMITED",S("OpenMouse can change only the Cosmic Byte Kilonova 3335IC's DPI stages, active stage and polling rate."));
c.define("m_drivers_redragon_m690_pro_hid","RedragonM690ProHidClient",{let class=c.class("RedragonM690ProHidClient",U,c.func(v_RedragonM690ProHidClient_fields_218,false,None,&[]),c.func(v_RedragonM690ProHidClient_constructor_30,false,None,&[]),&[(true,false,"isSupported",c.func(v_RedragonM690ProHidClient_isSupported_32,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_RedragonM690ProHidClient_supportedPollingRates_35,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RedragonM690ProHidClient_getDpiOptions_37,false,None,&[])),
(false,false,"open",c.func(v_RedragonM690ProHidClient_open_42,true,None,&[])),
(false,false,"close",c.func(v_RedragonM690ProHidClient_close_43,true,None,&[])),
(false,false,"readStatus",c.func(v_RedragonM690ProHidClient_readStatus_44,true,None,&[])),
(false,false,"readFullStatus",c.func(v_RedragonM690ProHidClient_readFullStatus_47,true,None,&[])),
(false,false,"kilonovaStatus",c.func(v_RedragonM690ProHidClient_kilonovaStatus_71,true,None,&[])),
(false,false,"kilonovaUnavailableStatus",c.func(v_RedragonM690ProHidClient_kilonovaUnavailableStatus_89,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RedragonM690ProHidClient_setDpiStageValue_92,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RedragonM690ProHidClient_setActiveDpiStage_101,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RedragonM690ProHidClient_setPollingRate_107,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_RedragonM690ProHidClient_setDpiStageColor_113,true,None,&[])),
(false,false,"setLighting",c.func(v_RedragonM690ProHidClient_setLighting_119,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RedragonM690ProHidClient_setButtonMapping_128,true,None,&[])),
(false,false,"lighting",c.func(v_RedragonM690ProHidClient_lighting_134,false,None,&[])),
(false,false,"product",c.func(v_RedragonM690ProHidClient_product_147,false,None,&[])),
(false,false,"prepare",c.func(v_RedragonM690ProHidClient_prepare_148,true,None,&[])),
(false,false,"identify",c.func(v_RedragonM690ProHidClient_identify_149,true,None,&[])),
(false,false,"unavailableStatus",c.func(v_RedragonM690ProHidClient_unavailableStatus_153,false,None,&[])),
(false,false,"readLink",c.func(v_RedragonM690ProHidClient_readLink_159,true,None,&[])),
(false,false,"ensureLinked",c.func(v_RedragonM690ProHidClient_ensureLinked_161,true,None,&[])),
(false,false,"readConfig",c.func(v_RedragonM690ProHidClient_readConfig_162,true,None,&[])),
(false,false,"readButtons",c.func(v_RedragonM690ProHidClient_readButtons_163,true,None,&[])),
(false,false,"writeConfig",c.func(v_RedragonM690ProHidClient_writeConfig_164,true,None,&[])),
(false,false,"writeButtons",c.func(v_RedragonM690ProHidClient_writeButtons_169,true,None,&[])),
(false,false,"writeBlocks",c.func(v_RedragonM690ProHidClient_writeBlocks_173,true,None,&[])),
(false,false,"sendBlock",c.func(v_RedragonM690ProHidClient_sendBlock_189,true,None,&[])),
(false,false,"shortCommand",c.func(v_RedragonM690ProHidClient_shortCommand_191,true,None,&[])),
(false,false,"readBlock",c.func(v_RedragonM690ProHidClient_readBlock_194,true,None,&[])),
(false,false,"request",c.func(v_RedragonM690ProHidClient_request_199,true,None,&[])),
(false,false,"receive",c.func(v_RedragonM690ProHidClient_receive_208,true,None,&[])),
(false,false,"run",c.func(v_RedragonM690ProHidClient_run_213,true,None,&[]))]);class});
Ok(U)
}
// hasVendorReports @ 35
fn v_hasVendorReports_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
let v_found_3=Cell::new(U);
store(&v_collections_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_found_3,if v_v_4.undef(){c.new_(c.global("Set"),&[])?}else{v_v_4});
{

{'v_loop_5: for elem in c.items(v_collections_2.get())?{c.step()?;let v_collection_6=Cell::new(U);store(&v_collection_6,elem);'v_loop_5_next: {{

if c.truth({let left=B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_6.get(),S("usage"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_USAGE")?))}else{left}}){{

{'v_loop_7: for elem in c.items({let left=c.get(v_collection_6.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_8=Cell::new(U);store(&v_report_8,elem);'v_loop_7_next: {let _=c.method(v_found_3.get(),S("add"),&[c.get(v_report_8.get(),S("reportId"))?])?;}}}
}}
let _=c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"hasVendorReports")?,U,&[{let left=c.get(v_collection_6.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},v_found_3.get()])?;
}}}}
return Ok(v_found_3.get());
}
Ok(U)
}
// callback @ 46
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_15=Cell::new(U);
store(&v_byte_15,arg(args,0));
Ok(c.method(c.method(v_byte_15.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// toHexColor @ 45
fn v_toHexColor_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_10=Cell::new(U);
let v_g_11=Cell::new(U);
let v_b_12=Cell::new(U);
let v_v_13=arg(args,0);store(&v_r_10,c.get(v_v_13,S("r"))?);store(&v_g_11,c.get(v_v_13,S("g"))?);store(&v_b_12,c.get(v_v_13,S("b"))?);
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_10.get(),v_g_11.get(),v_b_12.get()]),S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// parseColor @ 48
fn v_parseColor_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_17=Cell::new(U);
store(&v_color_17,arg(args,0));
{
let v_match_18=Cell::new(U);
store(&v_match_18,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[v_color_17.get()])?);
if c.truth(B(!c.truth(v_match_18.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO colour \""),v_color_17.get(),S("\" is not #rrggbb.")])])?);}
return Ok(c.obj(&[(S("r"),c.call(c.global("parseInt"),U,&[c.get(v_match_18.get(),D(1.0))?,D(16.0)])?),
(S("g"),c.call(c.global("parseInt"),U,&[c.get(v_match_18.get(),D(2.0))?,D(16.0)])?),
(S("b"),c.call(c.global("parseInt"),U,&[c.get(v_match_18.get(),D(3.0))?,D(16.0)])?)]));
}
Ok(U)
}
// callback @ 55
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_b_21=caps[0];
let v_byte_23=Cell::new(U);
let v_index_24=Cell::new(U);
store(&v_byte_23,arg(args,0));
store(&v_index_24,arg(args,1));
Ok(B(c.eq(v_byte_23.get(),c.get(c.val(v_b_21),v_index_24.get())?)))
}
// sameBytes @ 54
fn v_sameBytes_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_20=Cell::new(U);
let v_b_21=c.slot(U);
store(&v_a_20,arg(args,0));
c.assign(v_b_21,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_a_20.get(),S("length"))?,c.get(c.val(v_b_21),S("length"))?));if c.truth(left){c.method(v_a_20.get(),S("every"),&[c.func(v_callback_22,false,Some(this),&[v_b_21])])?}else{left}});
}
Ok(U)
}
// callback @ 57
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_26=caps[0];
let v_resolve_28=Cell::new(U);
store(&v_resolve_28,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_28.get(),c.val(v_ms_26)])?)
}
// callback @ 57
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_26=c.slot(U);
c.assign(v_ms_26,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_27,false,Some(this),&[v_ms_26])])?)
}
// NotM690ProError_constructor @ 59
fn v_NotM690ProError_constructor_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.base(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"NotM690ProError")?,this,&[S("This SinoWealth device's settings block is not the Redragon M690 PRO's; not touching it.")])?;
}
Ok(U)
}
// RedragonM690ProHidClient_constructor @ 110
fn v_RedragonM690ProHidClient_constructor_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_31=Cell::new(U);
store(&v_device_31,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_31.get())?};
}
Ok(U)
}
// RedragonM690ProHidClient_isSupported @ 113
fn v_RedragonM690ProHidClient_isSupported_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_33=Cell::new(U);
store(&v_device_33,arg(args,0));
{
let v_reports_34=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_33.get(),S("vendorId"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_PRODUCTS")?,S("has"),&[c.get(v_device_33.get(),S("productId"))?])?))){return Ok(B(false));}
store(&v_reports_34,c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"hasVendorReports")?,U,&[c.get(v_device_33.get(),S("collections"))?])?);
return Ok({let left=c.method(v_reports_34.get(),S("has"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BLOCK_REPORT_ID")?])?;if c.truth(left){c.method(v_reports_34.get(),S("has"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?])?}else{left}});
}
Ok(U)
}
// RedragonM690ProHidClient_supportedPollingRates @ 121
fn v_RedragonM690ProHidClient_supportedPollingRates_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("kilonova"))?){return Ok(c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));}
return Ok(c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_POLLING_RATES")?)?);v_v_36}));
}
Ok(U)
}
// RedragonM690ProHidClient_getDpiOptions @ 126
fn v_RedragonM690ProHidClient_getDpiOptions_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("kilonova"))?){{
let v_options_38=Cell::new(U);
store(&v_options_38,c.list(&[]));
{let v_dpi_40=Cell::new(U);store(&v_dpi_40,D(400.0));'v_loop_39: while c.truth(B(c.cmp(v_dpi_40.get(),D(16000.0))<=0.0)){c.step()?;'v_loop_39_next: {let _=c.method(v_options_38.get(),S("push"),&[v_dpi_40.get()])?;}let _={let old=v_dpi_40.get();let new=c.add(old,D(100.0));store(&v_dpi_40,new);new};}}
return Ok(v_options_38.get());
}}
return Ok(c.list(&{let mut v_v_41=Vec::new();v_v_41.extend(c.items(c.get(this,S("dpiLabels"))?)?);v_v_41}));
}
Ok(U)
}
// RedragonM690ProHidClient_open @ 135
fn v_RedragonM690ProHidClient_open_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// RedragonM690ProHidClient_close @ 139
fn v_RedragonM690ProHidClient_close_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 150
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("readFullStatus"),&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_46=Cell::new(U);store(&v_error_46,caught);{

return Ok(Flow::Return(c.method(this,S("unavailableStatus"),&[v_error_46.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// RedragonM690ProHidClient_readStatus @ 149
fn v_RedragonM690ProHidClient_readStatus_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_45,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 172
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_60=Cell::new(U);
store(&v_dpi_60,arg(args,0));
Ok({let left=v_dpi_60.get();if left.nil(){D(0.0)}else{left}})
}
// callback @ 216
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_66=Cell::new(U);
let v_v_67=arg(args,0);store(&v_button_66,c.get(v_v_67,D(0.0))?);
Ok(v_button_66.get())
}
// callback @ 215
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_69=Cell::new(U);
let v_v_70=arg(args,0);store(&v_action_69,c.get(v_v_70,D(1.0))?);
Ok(B(!c.truth(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTON_OPTIONS")?,S("includes"),&[v_action_69.get()])?)))
}
// RedragonM690ProHidClient_readFullStatus @ 160
fn v_RedragonM690ProHidClient_readFullStatus_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_identityBlock_48=Cell::new(U);
let v_block_49=Cell::new(U);
let v_product_50=Cell::new(U);
let v_wireless_51=Cell::new(U);
let v_linked_52=Cell::new(U);
let v_config_53=Cell::new(U);
let v_buttons_54=Cell::new(U);
let v_statusReply_55=Cell::new(U);
let v_status_56=Cell::new(U);
let v_stages_57=Cell::new(U);
let v_name_58=Cell::new(U);
store(&v_identityBlock_48,c.wait(c.method(this,S("identify"),&[])?)?);
if c.truth(c.get(this,S("kilonova"))?){return Ok(c.wait(c.method(this,S("kilonovaStatus"),&[])?)?);}
store(&v_block_49,{let left=v_identityBlock_48.get();if left.nil(){c.wait(c.method(this,S("readConfig"),&[])?)?}else{left}});
store(&v_product_50,c.method(this,S("product"),&[])?);
store(&v_wireless_51,B(c.eq(c.get(v_product_50.get(),S("connection"))?,S("Wireless"))));
store(&v_linked_52,{if c.truth(v_wireless_51.get()){c.wait(c.method(this,S("readLink"),&[])?)?}else{B(true)}});
store(&v_config_53,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeConfig")?,U,&[v_block_49.get(),c.get(this,S("dpiLabels"))?])?);
store(&v_buttons_54,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeButtons")?,U,&[c.wait(c.method(this,S("readButtons"),&[])?)?])?);
store(&v_statusReply_55,c.wait(c.method(this,S("shortCommand"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_STATUS")?])?)?);
store(&v_status_56,{if c.truth(v_statusReply_55.get()){c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeStatus")?,U,&[v_statusReply_55.get()])?}else{Null}});
store(&v_stages_57,c.method(c.get(v_config_53.get(),S("stages"))?,S("map"),&[c.func(v_callback_59,false,Some(this),&[])])?);
store(&v_name_58,c.concat(&[S("Redragon "),{let left=c.get(this,S("modelName"))?;if left.nil(){c.get(v_product_50.get(),S("name"))?}else{left}},S("")]));
return Ok(c.obj(&[(S("brand"),S("Redragon")),
(S("name"),v_name_58.get()),
(S("ui"),{let v_obj_61=c.obj(&[]);c.set(v_obj_61,S("family"),S("redragon-m690-pro"))?;
c.set(v_obj_61,S("settingsReady"),B(true))?;
c.set(v_obj_61,S("valuesVerified"),B(true))?;
c.set(v_obj_61,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_61,S("hideProcessingCard"),B(true))?;
c.set(v_obj_61,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(c.get(this,S("dpiLabels"))?,D(0.0))?),
(S("maxDpi"),c.get(c.get(this,S("dpiLabels"))?,D(c.num(c.get(c.get(this,S("dpiLabels"))?,S("length"))?)-c.num(D(1.0))))?),
(S("stepDpi"),D(50.0))]))?;
c.set(v_obj_61,S("defaultDisplayName"),v_name_58.get())?;
c.copy(v_obj_61,{if c.truth(B(c.eq(v_linked_52.get(),B(false)))){c.obj(&[(S("statusNote"),S("The mouse is off or asleep: the receiver shows its last values, and changes need the mouse awake."))])}else{{if c.truth({let left=v_wireless_51.get();if c.truth(left){B(c.eq(v_linked_52.get(),Null))}else{left}}){c.literal("{\"statusNote\":\"Battery level and the awake check need OpenMouse Bridge. Without it, changes made while the mouse is off or asleep are undone when it reconnects.\"}")?}else{{if c.truth({let left=B(!c.truth(v_wireless_51.get()));if c.truth(left){B(c.eq(v_status_56.get(),Null))}else{left}}){c.obj(&[(S("statusNote"),S("Charging status needs OpenMouse Bridge."))])}else{c.obj(&[])}}}}}})?;v_obj_61}),
(S("batteryPercent"),{if c.truth(B(c.eq(v_linked_52.get(),B(false)))){Null}else{{let left='v_opt_62: {c.get({let optional=v_status_56.get();if optional.nil(){break 'v_opt_62 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}}}}),
(S("batteryState"),{if c.truth({let left=B(!c.eq(v_linked_52.get(),B(false)));if c.truth(left){'v_opt_63: {c.get({let optional=v_status_56.get();if optional.nil(){break 'v_opt_63 U;}optional},S("charge"))?}}else{left}}){c.get(v_status_56.get(),S("charge"))?}else{S("Unknown")}}),
(S("dpi"),{let left=c.get(v_stages_57.get(),c.get(v_config_53.get(),S("activeStage"))?)?;if left.nil(){c.get(v_stages_57.get(),D(0.0))?}else{left}}),
(S("dpiStages"),v_stages_57.get()),
(S("dpiStageColors"),c.method(c.get(v_config_53.get(),S("stageColors"))?,S("map"),&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"toHexColor")?])?),
(S("activeDpiStage"),c.get(v_config_53.get(),S("activeStage"))?),
(S("pollingRateHz"),{let left=c.get(v_config_53.get(),S("pollingHz"))?;if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("buttonMappings"),v_buttons_54.get()),
(S("buttonOptions"),c.list(&{let mut v_v_64=Vec::new();v_v_64.extend(c.items(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTON_OPTIONS")?)?);v_v_64})),
(S("fixedButtons"),c.method(c.method(c.method(c.global("Object"),S("entries"),&[v_buttons_54.get()])?,S("filter"),&[c.func(v_callback_68,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_65,false,Some(this),&[])])?),
(S("lighting"),c.method(this,S("lighting"),&[v_config_53.get()])?),
(S("connectionType"),c.get(v_product_50.get(),S("connection"))?),
(S("connectionDetail"),{if c.truth(v_wireless_51.get()){{if c.truth(B(c.eq(v_linked_52.get(),B(false)))){S("2.4 GHz receiver, mouse off or asleep")}else{S("2.4 GHz receiver")}}}else{S("USB cable")}}),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// RedragonM690ProHidClient_kilonovaStatus @ 231
fn v_RedragonM690ProHidClient_kilonovaStatus_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wireless_72=Cell::new(U);
let v_linkReply_73=Cell::new(U);
let v_linked_74=Cell::new(U);
let v_statusReply_75=Cell::new(U);
let v_status_76=Cell::new(U);
let v_dpi_77=Cell::new(U);
let v_dpiStages_78=Cell::new(U);
let v_activeDpiStage_79=Cell::new(U);
let v_pollingRateHz_80=Cell::new(U);
let v_supportedPollingRates_81=Cell::new(U);
let v_name_82=Cell::new(U);
let v_notes_83=Cell::new(U);
store(&v_wireless_72,B(c.eq(c.get(c.method(this,S("product"),&[])?,S("connection"))?,S("Wireless"))));
store(&v_linkReply_73,{if c.truth(v_wireless_72.get()){c.wait(c.method(this,S("shortCommand"),&[c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CMD_LINK")?])?)?}else{Null}});
store(&v_linked_74,{if c.truth(v_wireless_72.get()){{if c.truth(v_linkReply_73.get()){c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthDecodeLink")?,U,&[v_linkReply_73.get()])?}else{Null}}}else{B(true)}});
store(&v_statusReply_75,c.wait(c.method(this,S("shortCommand"),&[c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CMD_STATUS")?])?)?);
store(&v_status_76,{if c.truth(v_statusReply_75.get()){c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthDecodeStatus")?,U,&[v_statusReply_75.get()])?}else{Null}});
store(&v_dpi_77,D(0.0));
store(&v_dpiStages_78,c.list(&[]));
store(&v_activeDpiStage_79,D(0.0));
store(&v_pollingRateHz_80,D(0.0));
store(&v_supportedPollingRates_81,U);
{let result=match (||->Result<Flow,V>{{
let v_block_84=Cell::new(U);
let v_config_85=Cell::new(U);
store(&v_block_84,c.wait(c.method(this,S("readBlock"),&[D(33.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?)?);
store(&v_config_85,c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthDecodeKilonovaConfig")?,U,&[v_block_84.get()])?);
let _={store(&v_dpiStages_78,c.get(v_config_85.get(),S("dpiStages"))?)};
let _={store(&v_activeDpiStage_79,c.get(v_config_85.get(),S("activeStage"))?)};
let _={store(&v_dpi_77,{let left={let left=c.get(v_dpiStages_78.get(),v_activeDpiStage_79.get())?;if left.nil(){c.get(v_dpiStages_78.get(),D(0.0))?}else{left}};if left.nil(){D(0.0)}else{left}})};
let _={store(&v_pollingRateHz_80,{let left=c.get(v_config_85.get(),S("pollingHz"))?;if left.nil(){D(0.0)}else{left}})};
let _={store(&v_supportedPollingRates_81,c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_name_82,c.concat(&[S(""),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("brand"))?,S(" "),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("name"))?,S("")]));
store(&v_notes_83,c.list(&[S("OpenMouse reads and can change this Cosmic Byte Kilonova 3335IC's DPI and polling rate from its onboard memory; other settings are not decoded.")]));
if c.truth(B(c.eq(v_linked_74.get(),B(false)))){let _=c.method(v_notes_83.get(),S("push"),&[S("The mouse is off or asleep; the receiver shows its last values.")])?;}else{if c.truth({let left=v_wireless_72.get();if c.truth(left){B(c.eq(v_linked_74.get(),Null))}else{left}}){let _=c.method(v_notes_83.get(),S("push"),&[S("The battery and awake check need OpenMouse Bridge.")])?;}else{if c.truth({let left=B(!c.truth(v_wireless_72.get()));if c.truth(left){B(c.eq(v_status_76.get(),Null))}else{left}}){let _=c.method(v_notes_83.get(),S("push"),&[S("Charging status needs OpenMouse Bridge.")])?;}}}
return Ok({let v_obj_86=c.obj(&[]);c.set(v_obj_86,S("brand"),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("brand"))?)?;
c.set(v_obj_86,S("name"),v_name_82.get())?;
c.set(v_obj_86,S("ui"),c.obj(&[(S("family"),S("sinowealth-kilonova-3335ic")),
(S("settingsReady"),B(c.cmp(c.get(v_dpiStages_78.get(),S("length"))?,D(0.0))>0.0)),
(S("valuesVerified"),B(c.cmp(c.get(v_dpiStages_78.get(),S("length"))?,D(0.0))>0.0)),
(S("forceShowBattery"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),v_name_82.get()),
(S("statusNote"),c.method(v_notes_83.get(),S("join"),&[S(" ")])?),
(S("dpiStageEditor"),{if c.truth(B(c.cmp(c.get(v_dpiStages_78.get(),S("length"))?,D(0.0))>0.0)){c.obj(&[(S("maxStages"),c.get(v_dpiStages_78.get(),S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),D(400.0)),
(S("maxDpi"),D(16000.0)),
(S("stepDpi"),D(100.0))])}else{U}})]))?;
c.set(v_obj_86,S("batteryPercent"),{if c.truth(B(c.eq(v_linked_74.get(),B(false)))){Null}else{{let left='v_opt_87: {c.get({let optional=v_status_76.get();if optional.nil(){break 'v_opt_87 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}}}})?;
c.set(v_obj_86,S("batteryState"),{if c.truth({let left=B(!c.eq(v_linked_74.get(),B(false)));if c.truth(left){'v_opt_88: {c.get({let optional=v_status_76.get();if optional.nil(){break 'v_opt_88 U;}optional},S("charge"))?}}else{left}}){c.get(v_status_76.get(),S("charge"))?}else{S("Unknown")}})?;
c.set(v_obj_86,S("dpi"),v_dpi_77.get())?;
c.set(v_obj_86,S("dpiStages"),v_dpiStages_78.get())?;
c.set(v_obj_86,S("activeDpiStage"),v_activeDpiStage_79.get())?;
c.set(v_obj_86,S("pollingRateHz"),v_pollingRateHz_80.get())?;
c.copy(v_obj_86,{if c.truth(v_supportedPollingRates_81.get()){c.obj(&[(S("supportedPollingRates"),v_supportedPollingRates_81.get())])}else{c.obj(&[])}})?;
c.set(v_obj_86,S("activeProfile"),Null)?;
c.set(v_obj_86,S("connectionType"),c.get(c.method(this,S("product"),&[])?,S("connection"))?)?;
c.set(v_obj_86,S("connectionDetail"),{if c.truth(v_wireless_72.get()){{if c.truth(B(c.eq(v_linked_74.get(),B(false)))){S("2.4 GHz receiver, mouse off or asleep")}else{S("2.4 GHz receiver")}}}else{S("USB cable")}})?;
c.set(v_obj_86,S("liftOffDistance"),Null)?;
c.set(v_obj_86,S("firmware"),c.list(&[]))?;v_obj_86});
}
Ok(U)
}
// RedragonM690ProHidClient_kilonovaUnavailableStatus @ 298
fn v_RedragonM690ProHidClient_kilonovaUnavailableStatus_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_90=Cell::new(U);
store(&v_error_90,arg(args,0));
{
let v_name_91=Cell::new(U);
store(&v_name_91,c.concat(&[S(""),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("brand"))?,S(" "),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("name"))?,S("")]));
return Ok(c.obj(&[(S("brand"),c.get(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_KILONOVA_3335IC")?,S("brand"))?),
(S("name"),v_name_91.get()),
(S("ui"),c.obj(&[(S("family"),S("sinowealth-kilonova-3335ic")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("forceShowBattery"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),v_name_91.get()),
(S("statusNote"),c.concat(&[S("The Cosmic Byte Kilonova 3335IC's settings could not be read ("),{if c.truth(B(c.is_a(v_error_90.get(),c.global("Error")))){c.get(v_error_90.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_90.get()])?}},S("); OpenMouse keeps trying.")]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),c.get(c.method(this,S("product"),&[])?,S("connection"))?),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// callback @ 326
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_94=caps[0];
let v_label_95=caps[1];
let v_stage_93=caps[2];
let v_block_98=Cell::new(U);
store(&v_block_98,arg(args,0));
{

let _={c.assign(v_label_95,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProNearestDpi")?,U,&[c.val(v_dpi_94),c.get(this,S("dpiLabels"))?])?)};
return Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithStageDpi")?,U,&[v_block_98.get(),c.val(v_stage_93),c.val(v_label_95),c.get(this,S("dpiLabels"))?])?);
}
Ok(U)
}
// callback @ 329
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_93=caps[0];
let v_kilonovaDpi_96=caps[1];
let v_block_100=Cell::new(U);
store(&v_block_100,arg(args,0));
Ok(c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthWithKilonovaStageDpi")?,U,&[v_block_100.get(),c.val(v_stage_93),c.val(v_kilonovaDpi_96)])?)
}
// RedragonM690ProHidClient_setDpiStageValue @ 323
fn v_RedragonM690ProHidClient_setDpiStageValue_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_93=c.slot(U);
let v_dpi_94=c.slot(U);
c.assign(v_stage_93,arg(args,0));
c.assign(v_dpi_94,arg(args,1));
{
let v_label_95=c.slot(U);
let v_kilonovaDpi_96=c.slot(U);
c.assign(v_label_95,c.val(v_dpi_94));
c.assign(v_kilonovaDpi_96,c.method(c.global("Math"),S("min"),&[D(16000.0),c.method(c.global("Math"),S("max"),&[D(400.0),D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.val(v_dpi_94))/c.num(D(100.0)))])?)*c.num(D(100.0)))])?])?);
let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_97,false,Some(this),&[v_dpi_94,v_label_95,v_stage_93]),c.func(v_callback_99,false,Some(this),&[v_stage_93,v_kilonovaDpi_96])])?)?;
return Ok({if c.truth(c.get(this,S("kilonova"))?){c.val(v_kilonovaDpi_96)}else{c.val(v_label_95)}});
}
Ok(U)
}
// callback @ 334
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_102=caps[0];
let v_block_104=Cell::new(U);
store(&v_block_104,arg(args,0));
Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithActiveStage")?,U,&[v_block_104.get(),c.val(v_stage_102)])?)
}
// callback @ 334
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_102=caps[0];
let v_block_106=Cell::new(U);
store(&v_block_106,arg(args,0));
Ok(c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthWithKilonovaActiveStage")?,U,&[v_block_106.get(),c.val(v_stage_102)])?)
}
// RedragonM690ProHidClient_setActiveDpiStage @ 333
fn v_RedragonM690ProHidClient_setActiveDpiStage_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_102=c.slot(U);
c.assign(v_stage_102,arg(args,0));
{

let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_103,false,Some(this),&[v_stage_102]),c.func(v_callback_105,false,Some(this),&[v_stage_102])])?)?;
return Ok(c.val(v_stage_102));
}
Ok(U)
}
// callback @ 338
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_108=caps[0];
let v_block_110=Cell::new(U);
store(&v_block_110,arg(args,0));
Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithPollingRate")?,U,&[v_block_110.get(),c.val(v_hz_108)])?)
}
// callback @ 338
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_108=caps[0];
let v_block_112=Cell::new(U);
store(&v_block_112,arg(args,0));
Ok(c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthWithKilonovaPollingRate")?,U,&[v_block_112.get(),c.val(v_hz_108)])?)
}
// RedragonM690ProHidClient_setPollingRate @ 337
fn v_RedragonM690ProHidClient_setPollingRate_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_108=c.slot(U);
c.assign(v_hz_108,arg(args,0));
{

let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_109,false,Some(this),&[v_hz_108]),c.func(v_callback_111,false,Some(this),&[v_hz_108])])?)?;
return Ok(c.val(v_hz_108));
}
Ok(U)
}
// callback @ 350
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_114=caps[0];
let v_rgb_116=caps[1];
let v_block_118=Cell::new(U);
store(&v_block_118,arg(args,0));
Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithStageColor")?,U,&[v_block_118.get(),c.val(v_stage_114),c.val(v_rgb_116)])?)
}
// RedragonM690ProHidClient_setDpiStageColor @ 348
fn v_RedragonM690ProHidClient_setDpiStageColor_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_114=c.slot(U);
let v_color_115=Cell::new(U);
c.assign(v_stage_114,arg(args,0));
store(&v_color_115,arg(args,1));
{
let v_rgb_116=c.slot(U);
c.assign(v_rgb_116,c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"parseColor")?,U,&[v_color_115.get()])?);
let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_117,false,Some(this),&[v_stage_114,v_rgb_116])])?)?;
}
Ok(U)
}
// callback @ 370
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_121=caps[0];
let v_lighting_120=caps[1];
let v_color_122=caps[2];
let v_block_124=Cell::new(U);
store(&v_block_124,arg(args,0));
{
let v_config_125=Cell::new(U);
let v_change_126=Cell::new(U);
store(&v_config_125,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeConfig")?,U,&[v_block_124.get()])?);
store(&v_change_126,c.obj(&[(S("effect"),c.val(v_effect_121))]));
if c.truth(B(c.eq(c.get(c.val(v_lighting_120),S("mode"))?,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_OFF")?))){{

let _={let obj=v_change_126.get();let key=S("brightness");c.set(obj,key,D(0.0))?};
}}else{{
let v_stored_127=Cell::new(U);
store(&v_stored_127,{if c.truth(B(c.eq(c.val(v_effect_121),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?))){c.get(c.get(c.get(v_config_125.get(),S("lighting"))?,S("steady"))?,S("brightness"))?}else{{if c.truth(B(c.eq(c.val(v_effect_121),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STREAMING")?))){c.get(c.get(c.get(v_config_125.get(),S("lighting"))?,S("streaming"))?,S("brightness"))?}else{c.get(c.get(c.get(v_config_125.get(),S("lighting"))?,S("breathing"))?,S("brightness"))?}}}});
if c.truth(B(!c.loose(c.get(c.val(v_lighting_120),S("brightness"))?,Null))){{

let _={let obj=v_change_126.get();let key=S("brightness");c.set(obj,key,c.add(c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?,S("indexOf"),&[c.get(c.val(v_lighting_120),S("brightness"))?])?,D(1.0)))?};
}}else{if c.truth(B(c.eq(v_stored_127.get(),D(0.0)))){{

let _={let obj=v_change_126.get();let key=S("brightness");c.set(obj,key,c.add(c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?,S("indexOf"),&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"DEFAULT_BRIGHTNESS")?])?,D(1.0)))?};
}}}
if c.truth({let left=B(!c.eq(c.val(v_effect_121),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?));if c.truth(left){B(!c.loose(c.get(c.val(v_lighting_120),S("speed"))?,Null))}else{left}}){let _={let obj=v_change_126.get();let key=S("speed");c.set(obj,key,D(c.num(c.get(c.val(v_lighting_120),S("speed"))?)-c.num(D(1.0))))?};}
if c.truth({let left=B(c.eq(c.val(v_effect_121),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?));if c.truth(left){c.val(v_color_122)}else{left}}){let _={let obj=v_change_126.get();let key=S("color");c.set(obj,key,c.val(v_color_122))?};}
}}
return Ok(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithLighting")?,U,&[v_block_124.get(),v_change_126.get()])?);
}
Ok(U)
}
// RedragonM690ProHidClient_setLighting @ 359
fn v_RedragonM690ProHidClient_setLighting_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_120=c.slot(U);
c.assign(v_lighting_120,arg(args,0));
{
let v_effect_121=c.slot(U);
let v_color_122=c.slot(U);
c.assign(v_effect_121,{if c.truth(c.get(c.val(v_lighting_120),S("mode"))?){c.get(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"LIGHTING_EFFECT_FOR_MODE")?,c.get(c.val(v_lighting_120),S("mode"))?)?}else{U}});
if c.truth(B(c.eq(c.val(v_effect_121),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO has no \""),c.get(c.val(v_lighting_120),S("mode"))?,S("\" lighting effect.")])])?);}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_120),S("speed"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"SPEEDS")?,S("includes"),&[c.get(c.val(v_lighting_120),S("speed"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO lighting speed "),c.get(c.val(v_lighting_120),S("speed"))?,S(" is outside 1-"),c.get(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"SPEEDS")?,S("length"))?,S(".")])])?);
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_120),S("brightness"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?,S("includes"),&[c.get(c.val(v_lighting_120),S("brightness"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon M690 PRO brightness "),c.get(c.val(v_lighting_120),S("brightness"))?,S("% is not one of "),c.method(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
c.assign(v_color_122,{if c.truth(B(c.loose(c.get(c.val(v_lighting_120),S("color"))?,Null))){Null}else{c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"parseColor")?,U,&[c.get(c.val(v_lighting_120),S("color"))?])?}});
let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_123,false,Some(this),&[v_effect_121,v_lighting_120,v_color_122])])?)?;
}
Ok(U)
}
// callback @ 400
fn v_callback_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_129=caps[0];
let v_action_130=caps[1];
let v_block_132=Cell::new(U);
store(&v_block_132,arg(args,0));
{
let v_next_133=Cell::new(U);
store(&v_next_133,c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProWithButtonAction")?,U,&[v_block_132.get(),c.val(v_button_129),c.val(v_action_130)])?);
if c.truth(B(!c.truth(c.method(c.method(c.global("Object"),S("values"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeButtons")?,U,&[v_next_133.get()])?])?,S("includes"),&[S("Left click")])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
return Ok(v_next_133.get());
}
Ok(U)
}
// RedragonM690ProHidClient_setButtonMapping @ 399
fn v_RedragonM690ProHidClient_setButtonMapping_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_129=c.slot(U);
let v_action_130=c.slot(U);
c.assign(v_button_129,arg(args,0));
c.assign(v_action_130,arg(args,1));
{

let _=c.wait(c.method(this,S("writeButtons"),&[c.func(v_callback_131,false,Some(this),&[v_button_129,v_action_130])])?)?;
}
Ok(U)
}
// RedragonM690ProHidClient_lighting @ 408
fn v_RedragonM690ProHidClient_lighting_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_135=Cell::new(U);
store(&v_config_135,arg(args,0));
{
let v_effect_136=Cell::new(U);
let v_steady_137=Cell::new(U);
let v_streaming_138=Cell::new(U);
let v_breathing_139=Cell::new(U);
let v_steadyColors_140=Cell::new(U);
let v_mode_141=Cell::new(U);
let v_brightness_142=Cell::new(U);
let v_speed_143=Cell::new(U);
let v_color_144=Cell::new(U);
let v_v_145=c.get(v_config_135.get(),S("lighting"))?;store(&v_effect_136,c.get(v_v_145,S("effect"))?);store(&v_steady_137,c.get(v_v_145,S("steady"))?);store(&v_streaming_138,c.get(v_v_145,S("streaming"))?);store(&v_breathing_139,c.get(v_v_145,S("breathing"))?);store(&v_steadyColors_140,c.get(v_v_145,S("steadyColors"))?);
store(&v_mode_141,Null);
store(&v_brightness_142,D(0.0));
store(&v_speed_143,Null);
if c.truth({let left=B(c.eq(v_effect_136.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?));if c.truth(left){B(c.eq(c.get(v_steady_137.get(),S("brightness"))?,D(0.0)))}else{left}}){{

let _={store(&v_mode_141,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_OFF")?)};
}}else{if c.truth(B(c.eq(v_effect_136.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STEADY")?))){{

let _={store(&v_mode_141,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_STATIC")?)};
let _={store(&v_brightness_142,c.get(v_steady_137.get(),S("brightness"))?)};
}}else{if c.truth(B(c.eq(v_effect_136.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_STREAMING")?))){{

let _={store(&v_mode_141,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_WAVE")?)};
let _={store(&v_brightness_142,c.get(v_streaming_138.get(),S("brightness"))?)};
let _={store(&v_speed_143,c.get(v_streaming_138.get(),S("speed"))?)};
}}else{if c.truth(B(c.eq(v_effect_136.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_EFFECT_BREATHING")?))){{

let _={store(&v_mode_141,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_BREATHING")?)};
let _={store(&v_brightness_142,c.get(v_breathing_139.get(),S("brightness"))?)};
let _={store(&v_speed_143,c.get(v_breathing_139.get(),S("speed"))?)};
}}}}}
store(&v_color_144,{let left=c.get(v_steadyColors_140.get(),c.get(v_steady_137.get(),S("slot"))?)?;if left.nil(){Null}else{left}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"LIGHTING_MODES")?),
(S("mode"),v_mode_141.get()),
(S("color"),{if c.truth(v_color_144.get()){c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"toHexColor")?,U,&[v_color_144.get()])?}else{Null}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_STATIC")?])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_WAVE")?,c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"MODE_BREATHING")?])),
(S("speeds"),c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"SPEEDS")?),
(S("speed"),{if c.truth({let left=B(!c.eq(v_speed_143.get(),Null));if c.truth(left){B(c.cmp(v_speed_143.get(),c.get(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"SPEEDS")?,S("length"))?)<0.0)}else{left}}){c.add(v_speed_143.get(),D(1.0))}else{c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"DEFAULT_SPEED")?}}),
(S("brightness"),{let left=c.get(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?,D(c.num(v_brightness_142.get())-c.num(D(1.0))))?;if left.nil(){c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"DEFAULT_BRIGHTNESS")?}else{left}}),
(S("brightnessLevels"),c.list(&{let mut v_v_146=Vec::new();v_v_146.extend(c.items(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BRIGHTNESS_PERCENT")?)?);v_v_146}))]));
}
Ok(U)
}
// RedragonM690ProHidClient_product @ 449
fn v_RedragonM690ProHidClient_product_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// RedragonM690ProHidClient_prepare @ 460
fn v_RedragonM690ProHidClient_prepare_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("identify"),&[])?)?);
}
Ok(U)
}
// RedragonM690ProHidClient_identify @ 464
fn v_RedragonM690ProHidClient_identify_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_block_150=Cell::new(U);
let v_device_151=Cell::new(U);
if c.truth(c.get(this,S("identified"))?){return Ok(Null);}
store(&v_block_150,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_device_151,c.call(c.load("m_sinowealth_index",super::m_sinowealth_index::init,"sinowealthDeviceOfBlock")?,U,&[v_block_150.get()])?);
if c.truth(B(c.eq(v_device_151.get(),Null))){return Err(c.new_(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"NotM690ProError")?,&[])?);}
let _={let obj=this;let key=S("kilonova");c.set(obj,key,B(!c.eq(v_device_151.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_M690_PRO")?)))?};
if c.truth(B(!c.truth(c.get(this,S("kilonova"))?))){{
let v_idReply_152=Cell::new(U);
store(&v_idReply_152,c.wait(c.method(this,S("shortCommand"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_IDENTIFY")?])?)?);
if c.truth({let left=v_idReply_152.get();if c.truth(left){B(c.eq(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeIdentity")?,U,&[v_idReply_152.get()])?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M910_KS_DEVICE_ID")?))}else{left}}){{

let _={let obj=this;let key=S("modelName");c.set(obj,key,S("M910-KS"))?};
let _={let obj=this;let key=S("dpiLabels");c.set(obj,key,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M910_KS_DPI_LABELS")?)?};
}}
if c.truth({let left=v_idReply_152.get();if !c.truth(left){B(c.eq(c.get(this,S("shortAnswers"))?,B(false)))}else{left}}){let _={let obj=this;let key=S("identified");c.set(obj,key,B(true))?};}
}}else{{

let _={let obj=this;let key=S("identified");c.set(obj,key,B(true))?};
}}
return Ok(v_block_150.get());
}
Ok(U)
}
// RedragonM690ProHidClient_unavailableStatus @ 486
fn v_RedragonM690ProHidClient_unavailableStatus_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_154=Cell::new(U);
store(&v_error_154,arg(args,0));
{
let v_product_155=Cell::new(U);
let v_name_156=Cell::new(U);
let v_statusNote_157=Cell::new(U);
if c.truth(c.get(this,S("kilonova"))?){return Ok(c.method(this,S("kilonovaUnavailableStatus"),&[v_error_154.get()])?);}
store(&v_product_155,c.method(this,S("product"),&[])?);
store(&v_name_156,c.concat(&[S("Redragon "),c.get(v_product_155.get(),S("name"))?,S("")]));
store(&v_statusNote_157,{if c.truth(B(c.is_a(v_error_154.get(),c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"NotM690ProError")?))){S("This device's settings block is not the Redragon M690 PRO's, so its settings are left alone.")}else{c.concat(&[S("The Redragon M690 PRO's settings could not be read ("),{if c.truth(B(c.is_a(v_error_154.get(),c.global("Error")))){c.get(v_error_154.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_154.get()])?}},S("); OpenMouse keeps trying.")])}});
return Ok(c.obj(&[(S("brand"),S("Redragon")),
(S("name"),{if c.truth(B(c.is_a(v_error_154.get(),c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"NotM690ProError")?))){{let left='v_opt_158: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_158 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){v_name_156.get()}else{left}}}else{v_name_156.get()}}),
(S("ui"),c.obj(&[(S("family"),S("redragon-m690-pro")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),v_name_156.get()),
(S("statusNote"),v_statusNote_157.get())])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),c.get(v_product_155.get(),S("connection"))?),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// RedragonM690ProHidClient_readLink @ 516
fn v_RedragonM690ProHidClient_readLink_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reply_160=Cell::new(U);
store(&v_reply_160,c.wait(c.method(this,S("shortCommand"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CMD_LINK")?])?)?);
return Ok({if c.truth(v_reply_160.get()){c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProDecodeLink")?,U,&[v_reply_160.get()])?}else{Null}});
}
Ok(U)
}
// RedragonM690ProHidClient_ensureLinked @ 520
fn v_RedragonM690ProHidClient_ensureLinked_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.eq(c.get(c.method(this,S("product"),&[])?,S("connection"))?,S("Wireless")))){return Ok(U);}
if c.truth(B(c.eq(c.wait(c.method(this,S("readLink"),&[])?)?,B(false)))){{

return Err(c.new_(c.global("Error"),&[S("The Redragon M690 PRO is off or asleep. Move it or switch it on, then try again.")])?);
}}
}
Ok(U)
}
// RedragonM690ProHidClient_readConfig @ 527
fn v_RedragonM690ProHidClient_readConfig_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("readBlock"),&[c.get(c.method(this,S("product"),&[])?,S("configCommand"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?)?);
}
Ok(U)
}
// RedragonM690ProHidClient_readButtons @ 530
fn v_RedragonM690ProHidClient_readButtons_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("readBlock"),&[c.get(c.method(this,S("product"),&[])?,S("buttonsCommand"))?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS_LENGTH")?])?)?);
}
Ok(U)
}
// callback @ 539
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_168=Cell::new(U);
store(&v_block_168,arg(args,0));
Ok(v_block_168.get())
}
// RedragonM690ProHidClient_writeConfig @ 538
fn v_RedragonM690ProHidClient_writeConfig_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_165=Cell::new(U);
let v_changeKilonova_166=Cell::new(U);
store(&v_change_165,arg(args,0));
store(&v_changeKilonova_166,arg(args,1));
{

let _=c.wait(c.method(this,S("writeBlocks"),&[v_change_165.get(),c.func(v_callback_167,false,Some(this),&[]),v_changeKilonova_166.get()])?)?;
}
Ok(U)
}
// callback @ 542
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_172=Cell::new(U);
store(&v_block_172,arg(args,0));
Ok(v_block_172.get())
}
// RedragonM690ProHidClient_writeButtons @ 541
fn v_RedragonM690ProHidClient_writeButtons_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_170=Cell::new(U);
store(&v_change_170,arg(args,0));
{

let _=c.wait(c.method(this,S("writeBlocks"),&[c.func(v_callback_171,false,Some(this),&[]),v_change_170.get()])?)?;
}
Ok(U)
}
// callback @ 550
fn v_callback_177(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changeKilonova_176=caps[0];
let v_changeConfig_174=caps[1];
let v_changeButtons_175=caps[2];


{
let v_config_178=Cell::new(U);
let v_buttons_179=Cell::new(U);
let v_configBack_180=Cell::new(U);
let v_buttonsBack_181=Cell::new(U);
let _=c.wait(c.method(this,S("prepare"),&[])?)?;
if c.truth(c.get(this,S("kilonova"))?){{
let v_original_182=Cell::new(U);
let v_config_183=Cell::new(U);
let v_configBack_184=Cell::new(U);
if c.truth(B(!c.truth(c.val(v_changeKilonova_176)))){return Err(c.new_(c.global("Error"),&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"KILONOVA_LIMITED")?])?);}
let _=c.wait(c.method(this,S("ensureLinked"),&[])?)?;
store(&v_original_182,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_config_183,c.call(c.val(v_changeKilonova_176),U,&[c.method(v_original_182.get(),S("slice"),&[])?])?);
{let v_i_186=Cell::new(U);store(&v_i_186,D(0.0));'v_loop_185: while c.truth(B(c.cmp(v_i_186.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?)<0.0)){c.step()?;'v_loop_185_next: {{
let v_allowed_187=Cell::new(U);
if c.truth(B(c.eq(c.get(v_original_182.get(),v_i_186.get())?,c.get(v_config_183.get(),v_i_186.get())?))){break 'v_loop_185_next;}
store(&v_allowed_187,{if c.truth(B(c.eq(v_i_186.get(),D(10.0)))){B(c.eq(D((c.int(c.get(v_original_182.get(),v_i_186.get())?)&c.int(D(240.0)))as f64),D((c.int(c.get(v_config_183.get(),v_i_186.get())?)&c.int(D(240.0)))as f64)))}else{{if c.truth(B(c.eq(v_i_186.get(),D(11.0)))){B(c.eq(D((c.int(c.get(v_original_182.get(),v_i_186.get())?)&c.int(D(15.0)))as f64),D((c.int(c.get(v_config_183.get(),v_i_186.get())?)&c.int(D(15.0)))as f64)))}else{{let left=B(c.cmp(v_i_186.get(),D(13.0))>=0.0);if c.truth(left){B(c.cmp(v_i_186.get(),D(24.0))<=0.0)}else{left}}}}}});
if c.truth(B(!c.truth(v_allowed_187.get()))){return Err(c.new_(c.global("Error"),&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"KILONOVA_LIMITED")?])?);}
}}let _={let old=v_i_186.get();let new=c.add(old,D(1.0));store(&v_i_186,new);old};}}
if c.truth(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sameBytes")?,U,&[c.method(v_original_182.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?,c.method(v_config_183.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?){return Ok(U);}
let _=c.wait(c.method(this,S("sendBlock"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeBlockWrite")?,U,&[v_config_183.get(),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?)?;
store(&v_configBack_184,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.truth(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sameBytes")?,U,&[c.method(v_configBack_184.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?,c.method(v_config_183.get(),S("subarray"),&[D(0.0),c.load("m_sinowealth_index",super::m_sinowealth_index::init,"SINOWEALTH_CONFIG_LENGTH")?])?])?))){{

return Err(c.new_(c.global("Error"),&[S("The Cosmic Byte Kilonova 3335IC did not keep the new settings (read-back differs).")])?);
}}
return Ok(U);
}}
let _=c.wait(c.method(this,S("ensureLinked"),&[])?)?;
store(&v_config_178,c.call(c.val(v_changeConfig_174),U,&[c.wait(c.method(this,S("readConfig"),&[])?)?])?);
store(&v_buttons_179,c.call(c.val(v_changeButtons_175),U,&[c.wait(c.method(this,S("readButtons"),&[])?)?])?);
let _=c.wait(c.method(this,S("sendBlock"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeBlockWrite")?,U,&[v_config_178.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_CONFIG_LENGTH")?])?])?)?;
let _=c.wait(c.method(this,S("sendBlock"),&[c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeBlockWrite")?,U,&[v_buttons_179.get(),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS_LENGTH")?,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BUTTONS_TRAILER")?])?])?)?;
let v_v_188=c.list(&[c.wait(c.method(this,S("readConfig"),&[])?)?,c.wait(c.method(this,S("readButtons"),&[])?)?]);store(&v_configBack_180,c.get(v_v_188,D(0.0))?);store(&v_buttonsBack_181,c.get(v_v_188,D(1.0))?);
if c.truth({let left=B(!c.truth(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sameBytes")?,U,&[v_configBack_180.get(),v_config_178.get()])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sameBytes")?,U,&[v_buttonsBack_181.get(),v_buttons_179.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Redragon M690 PRO did not keep the new settings (read-back differs).")])?);
}}
}
Ok(U)
}
// RedragonM690ProHidClient_writeBlocks @ 549
fn v_RedragonM690ProHidClient_writeBlocks_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changeConfig_174=c.slot(U);
let v_changeButtons_175=c.slot(U);
let v_changeKilonova_176=c.slot(U);
c.assign(v_changeConfig_174,arg(args,0));
c.assign(v_changeButtons_175,arg(args,1));
c.assign(v_changeKilonova_176,arg(args,2));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_177,true,Some(this),&[v_changeKilonova_176,v_changeConfig_174,v_changeButtons_175])])?)?;
}
Ok(U)
}
// RedragonM690ProHidClient_sendBlock @ 589
fn v_RedragonM690ProHidClient_sendBlock_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_190=Cell::new(U);
store(&v_frame_190,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BLOCK_REPORT_ID")?,c.get(c.method(v_frame_190.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sleep")?,U,&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"BLOCK_WRITE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// RedragonM690ProHidClient_shortCommand @ 598
fn v_RedragonM690ProHidClient_shortCommand_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_192=Cell::new(U);
store(&v_command_192,arg(args,0));
{
let v_reply_193=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("shortAnswers"))?,B(false)))){return Ok(Null);}
store(&v_reply_193,U);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?,c.get(c.method(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeCommand")?,U,&[v_command_192.get()])?,S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sleep")?,U,&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"COMMAND_DELAY_MS")?])?)?;
let _={store(&v_reply_193,c.wait(c.method(this,S("receive"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

if c.truth(B(c.eq(c.get(this,S("shortAnswers"))?,Null))){let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,B(false))?};}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{

let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProCheckCommandReply")?,U,&[v_reply_193.get(),v_command_192.get()])?;
let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,B(true))?};
return Ok(Flow::Return(v_reply_193.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 622
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_195=caps[0];
let v_length_196=caps[1];
let v_block_198=Cell::new(U);
store(&v_block_198,arg(args,0));
{

let _=c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProCheckBlock")?,U,&[v_block_198.get(),c.val(v_command_195),c.val(v_length_196)])?;
return Ok(c.method(v_block_198.get(),S("slice"),&[D(0.0),c.val(v_length_196)])?);
}
Ok(U)
}
// RedragonM690ProHidClient_readBlock @ 621
fn v_RedragonM690ProHidClient_readBlock_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_195=c.slot(U);
let v_length_196=c.slot(U);
c.assign(v_command_195,arg(args,0));
c.assign(v_length_196,arg(args,1));
{

return Ok(c.wait(c.method(this,S("request"),&[c.val(v_command_195),c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_BLOCK_REPORT_ID")?,c.func(v_callback_197,false,Some(this),&[v_command_195,v_length_196])])?)?);
}
Ok(U)
}
// RedragonM690ProHidClient_request @ 632
fn v_RedragonM690ProHidClient_request_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_200=Cell::new(U);
let v_reportId_201=Cell::new(U);
let v_accept_202=Cell::new(U);
store(&v_command_200,arg(args,0));
store(&v_reportId_201,arg(args,1));
store(&v_accept_202,arg(args,2));
{
let v_failure_203=Cell::new(U);
let v_reason_204=Cell::new(U);
store(&v_failure_203,Null);
{let v_attempt_206=Cell::new(U);store(&v_attempt_206,D(0.0));'v_loop_205: while c.truth(B(c.cmp(v_attempt_206.get(),c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_205_next: {{

if c.truth(B(c.cmp(v_attempt_206.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sleep")?,U,&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"READ_RETRY_DELAY_MS")?])?)?;}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_COMMAND_REPORT_ID")?,c.get(c.method(c.call(c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"redragonM690ProEncodeCommand")?,U,&[v_command_200.get()])?,S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"sleep")?,U,&[c.load("m_drivers_redragon_m690_pro_hid",super::m_drivers_redragon_m690_pro_hid::init,"COMMAND_DELAY_MS")?])?)?;
return Ok(Flow::Return(c.call(v_accept_202.get(),U,&[c.wait(c.method(this,S("receive"),&[v_reportId_201.get()])?)?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_207=Cell::new(U);store(&v_error_207,caught);{

let _={store(&v_failure_203,v_error_207.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_205;},Flow::Continue=>{break 'v_loop_205_next;}}}
}}let _={let old=v_attempt_206.get();let new=c.add(old,D(1.0));store(&v_attempt_206,new);old};}}
store(&v_reason_204,{if c.truth(B(c.is_a(v_failure_203.get(),c.global("Error")))){c.get(v_failure_203.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_failure_203.get()])?}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon M690 PRO did not answer command 0x"),c.method(c.method(v_command_200.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(" on report "),v_reportId_201.get(),S(" ("),v_reason_204.get(),S(").")])])?);
}
Ok(U)
}
// RedragonM690ProHidClient_receive @ 650
fn v_RedragonM690ProHidClient_receive_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_209=Cell::new(U);
store(&v_reportId_209,arg(args,0));
{
let v_view_210=Cell::new(U);
let v_bytes_211=Cell::new(U);
let v_out_212=Cell::new(U);
store(&v_view_210,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_209.get()])?)?);
store(&v_bytes_211,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_210.get(),S("buffer"))?,S("slice"),&[c.get(v_view_210.get(),S("byteOffset"))?,c.add(c.get(v_view_210.get(),S("byteOffset"))?,c.get(v_view_210.get(),S("byteLength"))?)])?])?);
if c.truth(B(c.eq(c.get(v_bytes_211.get(),D(0.0))?,v_reportId_209.get()))){return Ok(v_bytes_211.get());}
store(&v_out_212,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_bytes_211.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_out_212.get();let key=D(0.0);c.set(obj,key,v_reportId_209.get())?};
let _=c.method(v_out_212.get(),S("set"),&[v_bytes_211.get(),D(1.0)])?;
return Ok(v_out_212.get());
}
Ok(U)
}
// callback @ 662
fn v_callback_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 662
fn v_callback_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedragonM690ProHidClient_run @ 660
fn v_RedragonM690ProHidClient_run_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_214=Cell::new(U);
store(&v_operation_214,arg(args,0));
{
let v_result_215=Cell::new(U);
store(&v_result_215,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_214.get(),v_operation_214.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_215.get(),S("then"),&[c.func(v_callback_216,false,Some(this),&[]),c.func(v_callback_217,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_215.get())?);
}
Ok(U)
}
// RedragonM690ProHidClient_fields @ 0
fn v_RedragonM690ProHidClient_fields_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("identified");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("modelName");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiLabels");c.set(obj,key,c.load("m_redragon_m690_pro",super::m_redragon_m690_pro::init,"REDRAGON_M690_PRO_DPI_LABELS")?)?};
let _={let obj=this;let key=S("kilonova");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,Null)?};
}
Ok(U)
}
