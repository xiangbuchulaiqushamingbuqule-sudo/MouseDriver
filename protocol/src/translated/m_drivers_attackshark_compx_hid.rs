// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/attackshark/compx-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_attackshark_compx_hid","matchWiredModel",c.func(v_matchWiredModel_1,false,None,&[]));
c.define("m_drivers_attackshark_compx_hid","matchMidModel",c.func(v_matchMidModel_6,false,None,&[]));
c.define("m_drivers_attackshark_compx_hid","COMPX_VENDOR_ID",D(13652.0));
c.define("m_drivers_attackshark_compx_hid","ATTACK_SHARK_COMPX_WIRED_PID",D(62741.0));
c.define("m_drivers_attackshark_compx_hid","ATTACK_SHARK_COMPX_RECEIVER_PID",D(62743.0));
c.define("m_drivers_attackshark_compx_hid","ATTACK_SHARK_RECEIVER_NAME",c.pattern("\\bATTACK\\s+SHARK\\s+MOUSE\\b","i"));
c.define("m_drivers_attackshark_compx_hid","IDENTITY_COMMAND",D(1.0));
c.define("m_drivers_attackshark_compx_hid","ATTACK_SHARK_CID",D(124.0));
c.define("m_drivers_attackshark_compx_hid","IDENTIFY_RETRY_MS",D(3000.0));
c.define("m_drivers_attackshark_compx_hid","V2_AIR_20K_ADDRESS",D(225.0));
c.define("m_drivers_attackshark_compx_hid","COMPX_MODELS",c.list(&[c.obj(&[(S("model"),S("RS3 Ultra")),
(S("mid"),D(14.0)),
(S("wiredName"),c.pattern("\\bRS3\\s*ULTRA\\b","i")),
(S("maxDpi"),D(52000.0)),
(S("dpiStep"),D(2.0))]),c.obj(&[(S("model"),S("V2 Air")),
(S("mid"),D(19.0)),
(S("wiredName"),c.pattern("\\bV2\\s*AIR\\b","i")),
(S("maxDpi"),D(60000.0)),
(S("dpiStep"),D(2.0)),
(S("turboModeAddress"),c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"V2_AIR_20K_ADDRESS")?),
(S("supportsLongDistanceCommand"),B(true)),
(S("supportsReceiverLedCommand"),B(true)),
(S("supportsDpiLighting"),B(true)),
(S("independentTurboMode"),B(true)),
(S("supportsSensorPerformanceMode"),B(true)),
(S("supportsSeparateDpiAxes"),B(true))])]));
c.define("m_drivers_attackshark_compx_hid","AttackSharkCompxHidClient",{let class=c.class("AttackSharkCompxHidClient",c.load("m_drivers_scyrox_hid",super::m_drivers_scyrox_hid::init,"ScyroxHidClient")?,c.func(v_AttackSharkCompxHidClient_fields_62,false,None,&[]),U,&[(false,false,"close",c.func(v_AttackSharkCompxHidClient_close_10,true,None,&[])),
(false,false,"identify",c.func(v_AttackSharkCompxHidClient_identify_11,true,None,&[])),
(false,false,"resolvedSpec",c.func(v_AttackSharkCompxHidClient_resolvedSpec_15,false,None,&[])),
(false,false,"product",c.func(v_AttackSharkCompxHidClient_product_16,false,None,&[])),
(false,false,"displayName",c.func(v_AttackSharkCompxHidClient_displayName_20,false,None,&[])),
(false,false,"ensureReceiverIdentified",c.func(v_AttackSharkCompxHidClient_ensureReceiverIdentified_22,true,None,&[])),
(false,false,"turboModeAddress",c.func(v_AttackSharkCompxHidClient_turboModeAddress_24,false,None,&[])),
(false,false,"supportsLongDistanceCommand",c.func(v_AttackSharkCompxHidClient_supportsLongDistanceCommand_27,false,None,&[])),
(false,false,"supportsReceiverLedCommand",c.func(v_AttackSharkCompxHidClient_supportsReceiverLedCommand_29,false,None,&[])),
(false,false,"supportsDpiLighting",c.func(v_AttackSharkCompxHidClient_supportsDpiLighting_31,false,None,&[])),
(false,false,"linksTurboToPerformanceMode",c.func(v_AttackSharkCompxHidClient_linksTurboToPerformanceMode_33,false,None,&[])),
(false,false,"requiresPerformanceModeForTurbo",c.func(v_AttackSharkCompxHidClient_requiresPerformanceModeForTurbo_35,false,None,&[])),
(false,false,"supportsSensorPerformanceMode",c.func(v_AttackSharkCompxHidClient_supportsSensorPerformanceMode_37,false,None,&[])),
(false,false,"supportsSeparateDpiAxes",c.func(v_AttackSharkCompxHidClient_supportsSeparateDpiAxes_39,false,None,&[])),
(false,false,"setSensorMode",c.func(v_AttackSharkCompxHidClient_setSensorMode_41,true,None,&[])),
(false,false,"setTurboMode",c.func(v_AttackSharkCompxHidClient_setTurboMode_43,true,None,&[])),
(false,false,"setLongRangeMode",c.func(v_AttackSharkCompxHidClient_setLongRangeMode_45,true,None,&[])),
(false,false,"setReceiverLedModes",c.func(v_AttackSharkCompxHidClient_setReceiverLedModes_47,true,None,&[])),
(false,false,"setDpiLighting",c.func(v_AttackSharkCompxHidClient_setDpiLighting_50,true,None,&[])),
(false,false,"setDpiStageAxes",c.func(v_AttackSharkCompxHidClient_setDpiStageAxes_54,true,None,&[])),
(true,false,"isSupported",c.func(v_AttackSharkCompxHidClient_isSupported_58,false,None,&[]))]);class});
Ok(U)
}
// callback @ 49
fn v_callback_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_3=caps[0];
let v_spec_5=Cell::new(U);
store(&v_spec_5,arg(args,0));
Ok(c.method(c.get(v_spec_5.get(),S("wiredName"))?,S("test"),&[c.val(v_name_3)])?)
}
// matchWiredModel @ 47
fn v_matchWiredModel_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productName_2=Cell::new(U);
store(&v_productName_2,arg(args,0));
{
let v_name_3=c.slot(U);
c.assign(v_name_3,{let left=v_productName_2.get();if left.nil(){S("")}else{left}});
return Ok(c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"COMPX_MODELS")?,S("find"),&[c.func(v_callback_4,false,Some(this),&[v_name_3])])?);
}
Ok(U)
}
// callback @ 52
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mid_7=caps[0];
let v_spec_9=Cell::new(U);
store(&v_spec_9,arg(args,0));
Ok(B(c.eq(c.get(v_spec_9.get(),S("mid"))?,c.val(v_mid_7))))
}
// matchMidModel @ 51
fn v_matchMidModel_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mid_7=c.slot(U);
c.assign(v_mid_7,arg(args,0));
{

return Ok(c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"COMPX_MODELS")?,S("find"),&[c.func(v_callback_8,false,Some(this),&[v_mid_7])])?);
}
Ok(U)
}
// AttackSharkCompxHidClient_close @ 66
fn v_AttackSharkCompxHidClient_close_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("close"))?,this,&[])?)?;
let _={let obj=this;let key=S("attackSharkIdentitySettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("nextAttackSharkIdentifyAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("identifiedSpec");c.set(obj,key,Null)?};
}
Ok(U)
}
// AttackSharkCompxHidClient_identify @ 72
fn v_AttackSharkCompxHidClient_identify_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=c.get(this,S("attackSharkIdentitySettled"))?;if !c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,c.get(this,S("nextAttackSharkIdentifyAt"))?)<0.0)}else{left}}){return Ok(U);}
if c.truth(B(!c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_COMPX_RECEIVER_PID")?))){{

let _={let obj=this;let key=S("attackSharkIdentitySettled");c.set(obj,key,B(true))?};
return Ok(U);
}}
{let result=match (||->Result<Flow,V>{{
let v_reply_12=Cell::new(U);
let v_identity_13=Cell::new(U);
store(&v_reply_12,c.wait(c.method(this,S("request"),&[c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"IDENTITY_COMMAND")?,D(0.0),c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxEncodeHandshake")?,U,&[c.load("m_scyrox_index",super::m_scyrox_index::init,"SCYROX_HANDSHAKE_KEY")?])?])?)?);
store(&v_identity_13,c.call(c.load("m_scyrox_index",super::m_scyrox_index::init,"scyroxDecodeHandshake")?,U,&[v_reply_12.get()])?);
let _={let obj=this;let key=S("attackSharkIdentitySettled");c.set(obj,key,B(true))?};
let _={let obj=this;let key=S("identifiedSpec");c.set(obj,key,{if c.truth(B(c.eq('v_opt_14: {c.get({let optional=v_identity_13.get();if optional.nil(){break 'v_opt_14 U;}optional},S("cid"))?},c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_CID")?))){{let left=c.call(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"matchMidModel")?,U,&[c.get(v_identity_13.get(),S("mid"))?])?;if left.nil(){Null}else{left}}}else{Null}})?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={let obj=this;let key=S("nextAttackSharkIdentifyAt");c.set(obj,key,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"IDENTIFY_RETRY_MS")?))?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// AttackSharkCompxHidClient_resolvedSpec @ 97
fn v_AttackSharkCompxHidClient_resolvedSpec_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=c.call(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"matchWiredModel")?,U,&[c.get(c.get(this,S("device"))?,S("productName"))?])?;if left.nil(){c.get(this,S("identifiedSpec"))?}else{left}};if left.nil(){U}else{left}});
}
Ok(U)
}
// AttackSharkCompxHidClient_product @ 100
fn v_AttackSharkCompxHidClient_product_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_product_17=Cell::new(U);
let v_spec_18=Cell::new(U);
store(&v_product_17,c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("product"))?,this,&[])?);
if c.truth(B(!c.truth(v_product_17.get()))){return Ok(U);}
store(&v_spec_18,c.method(this,S("resolvedSpec"),&[])?);
return Ok({let v_obj_19=c.obj(&[]);c.copy(v_obj_19,v_product_17.get())?;
c.set(v_obj_19,S("brand"),S("Attack Shark"))?;
c.set(v_obj_19,S("model"),{if c.truth(v_spec_18.get()){c.get(v_spec_18.get(),S("model"))?}else{S("Mouse")}})?;
c.copy(v_obj_19,{if c.truth(v_spec_18.get()){c.obj(&[(S("maxDpi"),c.get(v_spec_18.get(),S("maxDpi"))?),
(S("dpiStep"),c.get(v_spec_18.get(),S("dpiStep"))?)])}else{c.obj(&[])}})?;v_obj_19});
}
Ok(U)
}
// AttackSharkCompxHidClient_displayName @ 112
fn v_AttackSharkCompxHidClient_displayName_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_spec_21=Cell::new(U);
store(&v_spec_21,c.method(this,S("resolvedSpec"),&[])?);
return Ok({if c.truth(v_spec_21.get()){c.concat(&[S("Attack Shark "),c.get(v_spec_21.get(),S("model"))?,S("")])}else{S("Attack Shark Mouse")}});
}
Ok(U)
}
// callback @ 118
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("identify"),&[])?)?;
}
Ok(U)
}
// AttackSharkCompxHidClient_ensureReceiverIdentified @ 116
fn v_AttackSharkCompxHidClient_ensureReceiverIdentified_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=B(!c.truth(c.method(this,S("resolvedSpec"),&[])?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_COMPX_RECEIVER_PID")?))}else{left}}){{

let _=c.wait(c.method(this,S("transaction"),&[c.func(v_callback_23,true,Some(this),&[])])?)?;
}}
}
Ok(U)
}
// AttackSharkCompxHidClient_turboModeAddress @ 123
fn v_AttackSharkCompxHidClient_turboModeAddress_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_spec_25=Cell::new(U);
store(&v_spec_25,c.method(this,S("resolvedSpec"),&[])?);
if c.truth({let left=B(!c.truth(v_spec_25.get()));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_COMPX_RECEIVER_PID")?))}else{left}}){{

return Ok(Null);
}}
return Ok({let left='v_opt_26: {c.get({let optional=v_spec_25.get();if optional.nil(){break 'v_opt_26 U;}optional},S("turboModeAddress"))?};if left.nil(){c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("turboModeAddress"))?,this,&[])?}else{left}});
}
Ok(U)
}
// AttackSharkCompxHidClient_supportsLongDistanceCommand @ 130
fn v_AttackSharkCompxHidClient_supportsLongDistanceCommand_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_28: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_28 U;}optional},S("supportsLongDistanceCommand"))?},B(true))));
}
Ok(U)
}
// AttackSharkCompxHidClient_supportsReceiverLedCommand @ 133
fn v_AttackSharkCompxHidClient_supportsReceiverLedCommand_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_30: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_30 U;}optional},S("supportsReceiverLedCommand"))?},B(true))));
}
Ok(U)
}
// AttackSharkCompxHidClient_supportsDpiLighting @ 136
fn v_AttackSharkCompxHidClient_supportsDpiLighting_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_32: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_32 U;}optional},S("supportsDpiLighting"))?},B(true))));
}
Ok(U)
}
// AttackSharkCompxHidClient_linksTurboToPerformanceMode @ 139
fn v_AttackSharkCompxHidClient_linksTurboToPerformanceMode_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth('v_opt_34: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_34 U;}optional},S("independentTurboMode"))?}){B(false)}else{c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("linksTurboToPerformanceMode"))?,this,&[])?}});
}
Ok(U)
}
// AttackSharkCompxHidClient_requiresPerformanceModeForTurbo @ 142
fn v_AttackSharkCompxHidClient_requiresPerformanceModeForTurbo_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth('v_opt_36: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_36 U;}optional},S("independentTurboMode"))?}){B(false)}else{c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("requiresPerformanceModeForTurbo"))?,this,&[])?}});
}
Ok(U)
}
// AttackSharkCompxHidClient_supportsSensorPerformanceMode @ 145
fn v_AttackSharkCompxHidClient_supportsSensorPerformanceMode_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_38: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_38 U;}optional},S("supportsSensorPerformanceMode"))?},B(true))));
}
Ok(U)
}
// AttackSharkCompxHidClient_supportsSeparateDpiAxes @ 148
fn v_AttackSharkCompxHidClient_supportsSeparateDpiAxes_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_40: {c.get({let optional=c.method(this,S("resolvedSpec"),&[])?;if optional.nil(){break 'v_opt_40 U;}optional},S("supportsSeparateDpiAxes"))?},B(true))));
}
Ok(U)
}
// AttackSharkCompxHidClient_setSensorMode @ 151
fn v_AttackSharkCompxHidClient_setSensorMode_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_42=Cell::new(U);
store(&v_mode_42,arg(args,0));
{

let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("setSensorMode"))?,this,&[v_mode_42.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_setTurboMode @ 155
fn v_AttackSharkCompxHidClient_setTurboMode_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_44=Cell::new(U);
store(&v_enabled_44,arg(args,0));
{

let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("setTurboMode"))?,this,&[v_enabled_44.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_setLongRangeMode @ 159
fn v_AttackSharkCompxHidClient_setLongRangeMode_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_46=Cell::new(U);
store(&v_enabled_46,arg(args,0));
{

let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("setLongRangeMode"))?,this,&[v_enabled_46.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_setReceiverLedModes @ 163
fn v_AttackSharkCompxHidClient_setReceiverLedModes_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modes_48=Cell::new(U);
store(&v_modes_48,arg(args,0));
{
let v_snapshot_49=Cell::new(U);
store(&v_snapshot_49,c.list(&[c.get(v_modes_48.get(),D(0.0))?,c.get(v_modes_48.get(),D(1.0))?,c.get(v_modes_48.get(),D(2.0))?]));
let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("setReceiverLedModes"))?,this,&[v_snapshot_49.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_setDpiLighting @ 168
fn v_AttackSharkCompxHidClient_setDpiLighting_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_51=Cell::new(U);
let v_brightness_52=Cell::new(U);
let v_speed_53=Cell::new(U);
store(&v_mode_51,arg(args,0));
store(&v_brightness_52,arg(args,1));
store(&v_speed_53,arg(args,2));
{

let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"AttackSharkCompxHidClient")?,this,S("setDpiLighting"))?,this,&[v_mode_51.get(),v_brightness_52.get(),v_speed_53.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_setDpiStageAxes @ 172
fn v_AttackSharkCompxHidClient_setDpiStageAxes_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_55=Cell::new(U);
let v_x_56=Cell::new(U);
let v_y_57=Cell::new(U);
store(&v_stage_55,arg(args,0));
store(&v_x_56,arg(args,1));
store(&v_y_57,arg(args,2));
{

let _=c.wait(c.method(this,S("ensureReceiverIdentified"),&[])?)?;
if c.truth(B(!c.truth(c.method(this,S("supportsSeparateDpiAxes"),&[])?))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support separate X/Y DPI axes.")])?);
}}
return Ok(c.wait(c.method(this,S("writeStageAxes"),&[v_stage_55.get(),v_x_56.get(),v_y_57.get()])?)?);
}
Ok(U)
}
// AttackSharkCompxHidClient_isSupported @ 179
fn v_AttackSharkCompxHidClient_isSupported_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_59=Cell::new(U);
store(&v_device_59,arg(args,0));
{
let v_isWiredModel_60=Cell::new(U);
let v_isGenericAttackSharkReceiver_61=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_59.get(),S("vendorId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"COMPX_VENDOR_ID")?))){return Ok(B(false));}
store(&v_isWiredModel_60,{let left=B(c.eq(c.get(v_device_59.get(),S("productId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_COMPX_WIRED_PID")?));if c.truth(left){B(!c.eq(c.call(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"matchWiredModel")?,U,&[c.get(v_device_59.get(),S("productName"))?])?,U))}else{left}});
store(&v_isGenericAttackSharkReceiver_61,{let left=B(c.eq(c.get(v_device_59.get(),S("productId"))?,c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_COMPX_RECEIVER_PID")?));if c.truth(left){c.method(c.load("m_drivers_attackshark_compx_hid",super::m_drivers_attackshark_compx_hid::init,"ATTACK_SHARK_RECEIVER_NAME")?,S("test"),&[{let left=c.get(v_device_59.get(),S("productName"))?;if left.nil(){S("")}else{left}}])?}else{left}});
return Ok({let left={let left=v_isWiredModel_60.get();if !c.truth(left){v_isGenericAttackSharkReceiver_61.get()}else{left}};if c.truth(left){c.method(c.load("m_drivers_lamzu_atlantis_hid",super::m_drivers_lamzu_atlantis_hid::init,"LamzuAtlantisHidClient")?,S("hasConfigCollection"),&[v_device_59.get()])?}else{left}});
}
Ok(U)
}
// AttackSharkCompxHidClient_fields @ 0
fn v_AttackSharkCompxHidClient_fields_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("attackSharkIdentitySettled");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("nextAttackSharkIdentifyAt");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("identifiedSpec");c.set(obj,key,Null)?};
}
Ok(U)
}
