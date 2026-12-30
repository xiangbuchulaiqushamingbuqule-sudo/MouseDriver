// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/finalmouse/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_finalmouse_hid","FINALMOUSE_VENDOR_ID",c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_VENDOR_ID")?);
c.define("m_drivers_finalmouse_hid","FINALMOUSE_ULX_DONGLE_PRODUCT_ID",D(256.0));
c.define("m_drivers_finalmouse_hid","FINALMOUSE_DISPLAY_NAME",S("Finalmouse UltralightX"));
c.define("m_drivers_finalmouse_hid","FINALMOUSE_SLX_DISPLAY_NAME",S("Finalmouse Starlight X"));
c.define("m_drivers_finalmouse_hid","POLLING_RATES",c.list(&[D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_finalmouse_hid","DPI_MIN",D(50.0));
c.define("m_drivers_finalmouse_hid","DPI_MAX",D(26000.0));
c.define("m_drivers_finalmouse_hid","FinalmouseHidClient",{let class=c.class("FinalmouseHidClient",U,c.func(v_FinalmouseHidClient_fields_148,false,None,&[]),c.func(v_FinalmouseHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_FinalmouseHidClient_isSupported_3,false,None,&[])),
(false,true,"isSlxMouse",c.func(v_FinalmouseHidClient_isSlxMouse_11,false,None,&[])),
(false,true,"isSlxDongle",c.func(v_FinalmouseHidClient_isSlxDongle_12,false,None,&[])),
(false,true,"isSlx",c.func(v_FinalmouseHidClient_isSlx_13,false,None,&[])),
(false,true,"txReport",c.func(v_FinalmouseHidClient_txReport_14,false,None,&[])),
(false,false,"open",c.func(v_FinalmouseHidClient_open_15,true,None,&[])),
(false,false,"close",c.func(v_FinalmouseHidClient_close_16,true,None,&[])),
(false,false,"displayName",c.func(v_FinalmouseHidClient_displayName_17,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_FinalmouseHidClient_pollIntervalMs_18,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_FinalmouseHidClient_getDpiOptions_19,false,None,&[])),
(false,false,"readStatus",c.func(v_FinalmouseHidClient_readStatus_23,true,None,&[])),
(false,false,"liftOffStatus",c.func(v_FinalmouseHidClient_liftOffStatus_48,false,None,&[])),
(false,false,"setDpi",c.func(v_FinalmouseHidClient_setDpi_53,true,None,&[])),
(false,false,"setPollingRate",c.func(v_FinalmouseHidClient_setPollingRate_55,true,None,&[])),
(false,true,"supportedPollingRates",c.func(v_FinalmouseHidClient_supportedPollingRates_58,false,None,&[])),
(false,false,"setMotionSync",c.func(v_FinalmouseHidClient_setMotionSync_59,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_FinalmouseHidClient_setLiftOffDistance_61,true,None,&[])),
(false,false,"setDongleLedMode",c.func(v_FinalmouseHidClient_setDongleLedMode_64,true,None,&[])),
(false,false,"setTournamentScrollMode",c.func(v_FinalmouseHidClient_setTournamentScrollMode_67,true,None,&[])),
(false,false,"setTournamentScrollTimeout",c.func(v_FinalmouseHidClient_setTournamentScrollTimeout_69,true,None,&[])),
(false,false,"setLiftOffScale",c.func(v_FinalmouseHidClient_setLiftOffScale_71,true,None,&[])),
(false,false,"setPawLodMm",c.func(v_FinalmouseHidClient_setPawLodMm_73,true,None,&[])),
(false,false,"setClickMode",c.func(v_FinalmouseHidClient_setClickMode_76,true,None,&[])),
(false,false,"setTmrActuation",c.func(v_FinalmouseHidClient_setTmrActuation_83,true,None,&[])),
(false,false,"setTmrMsp",c.func(v_FinalmouseHidClient_setTmrMsp_92,true,None,&[])),
(false,false,"setActiveProfile",c.func(v_FinalmouseHidClient_setActiveProfile_95,true,None,&[])),
(false,false,"setProfileData",c.func(v_FinalmouseHidClient_setProfileData_98,true,None,&[])),
(false,false,"setProfileName",c.func(v_FinalmouseHidClient_setProfileName_102,true,None,&[])),
(false,false,"setProfileEnabled",c.func(v_FinalmouseHidClient_setProfileEnabled_106,true,None,&[])),
(false,false,"setDongleLedData",c.func(v_FinalmouseHidClient_setDongleLedData_109,true,None,&[])),
(false,false,"setIndicatorColor",c.func(v_FinalmouseHidClient_setIndicatorColor_112,true,None,&[])),
(false,false,"setLedBrightness",c.func(v_FinalmouseHidClient_setLedBrightness_116,true,None,&[])),
(false,false,"requestPairing",c.func(v_FinalmouseHidClient_requestPairing_118,true,None,&[])),
(false,false,"setPairing",c.func(v_FinalmouseHidClient_setPairing_119,true,None,&[])),
(false,false,"clearPairing",c.func(v_FinalmouseHidClient_clearPairing_121,true,None,&[])),
(false,false,"reboot",c.func(v_FinalmouseHidClient_reboot_122,true,None,&[])),
(false,false,"requireSlx",c.func(v_FinalmouseHidClient_requireSlx_124,false,None,&[])),
(false,false,"assertProfileIndex",c.func(v_FinalmouseHidClient_assertProfileIndex_126,false,None,&[])),
(false,false,"writeU16",c.func(v_FinalmouseHidClient_writeU16_129,true,None,&[])),
(false,false,"write",c.func(v_FinalmouseHidClient_write_132,true,None,&[])),
(false,false,"waitFor",c.func(v_FinalmouseHidClient_waitFor_138,true,None,&[]))]);class});
Ok(U)
}
// FinalmouseHidClient_constructor @ 32
fn v_FinalmouseHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 39
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_7.get(),S("usagePage"))?,D(65280.0)));if c.truth(left){B(c.eq(c.get(v_collection_7.get(),S("usage"))?,D(1.0)))}else{left}})
}
// callback @ 48
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_10=Cell::new(U);
store(&v_collection_10,arg(args,0));
Ok(B(c.eq(c.get(v_collection_10.get(),S("usagePage"))?,D(65280.0))))
}
// FinalmouseHidClient_isSupported @ 35
fn v_FinalmouseHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_slxPids_5=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_VENDOR_ID")?))){return Ok(B(false));}
if c.truth({let left=B(c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_ULX_DONGLE_PRODUCT_ID")?));if c.truth(left){c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_6,false,Some(this),&[])])?}else{left}}){return Ok(B(true));}
store(&v_slxPids_5,c.list(&{let mut v_v_8=Vec::new();v_v_8.extend(c.items(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_SLX_DONGLE_PRODUCT_IDS")?)?);v_v_8.extend(c.items(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_SLX_MOUSE_PRODUCT_IDS")?)?);v_v_8}));
return Ok({let left=c.method(v_slxPids_5.get(),S("includes"),&[c.get(v_device_4.get(),S("productId"))?])?;if c.truth(left){c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// FinalmouseHidClient_isSlxMouse @ 51
fn v_FinalmouseHidClient_isSlxMouse_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_SLX_MOUSE_PRODUCT_IDS")?,S("includes"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// FinalmouseHidClient_isSlxDongle @ 55
fn v_FinalmouseHidClient_isSlxDongle_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_SLX_DONGLE_PRODUCT_IDS")?,S("includes"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// FinalmouseHidClient_isSlx @ 59
fn v_FinalmouseHidClient_isSlx_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(this,S("isSlxDongle"))?;if !c.truth(left){c.get(this,S("isSlxMouse"))?}else{left}});
}
Ok(U)
}
// FinalmouseHidClient_txReport @ 63
fn v_FinalmouseHidClient_txReport_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("isSlx"))?){c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slx"))?}else{c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("main"))?}});
}
Ok(U)
}
// FinalmouseHidClient_open @ 66
fn v_FinalmouseHidClient_open_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("listenerAttached"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// FinalmouseHidClient_close @ 74
fn v_FinalmouseHidClient_close_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("listenerAttached"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// FinalmouseHidClient_displayName @ 82
fn v_FinalmouseHidClient_displayName_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("isSlx"))?){c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_SLX_DISPLAY_NAME")?}else{c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_DISPLAY_NAME")?}});
}
Ok(U)
}
// FinalmouseHidClient_pollIntervalMs @ 85
fn v_FinalmouseHidClient_pollIntervalMs_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(10000.0));
}
Ok(U)
}
// callback @ 89
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___21=Cell::new(U);
let v_index_22=Cell::new(U);
store(&v___21,arg(args,0));
store(&v_index_22,arg(args,1));
Ok(c.add(c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"DPI_MIN")?,v_index_22.get()))
}
// FinalmouseHidClient_getDpiOptions @ 88
fn v_FinalmouseHidClient_getDpiOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"DPI_MAX")?)-c.num(c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"DPI_MIN")?)),D(1.0)))]),c.func(v_callback_20,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 123
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_revision_24=caps[0];
let v_state_28=caps[1];


Ok({let left={let left=B(c.cmp(c.get(this,S("reportRevision"))?,c.val(v_revision_24))>0.0);if c.truth(left){B(!c.eq(c.get(c.val(v_state_28),S("dpi"))?,U))}else{left}};if c.truth(left){B(!c.eq(c.get(c.val(v_state_28),S("pollingRateHz"))?,U))}else{left}})
}
// callback @ 128
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_seen_36=caps[0];


Ok(B(c.cmp(c.get(this,S("reportRevision"))?,c.val(v_seen_36))>0.0))
}
// callback @ 137
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_39=Cell::new(U);
store(&v_value_39,arg(args,0));
Ok(B(!c.eq(v_value_39.get(),Null)))
}
// callback @ 143
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_41=Cell::new(U);
store(&v_value_41,arg(args,0));
Ok(B(!c.eq(v_value_41.get(),Null)))
}
// FinalmouseHidClient_readStatus @ 91
fn v_FinalmouseHidClient_readStatus_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_revision_24=c.slot(U);
let v_slx_25=Cell::new(U);
let v_slxMouse_26=Cell::new(U);
let v_tx_27=Cell::new(U);
let v_state_28=c.slot(U);
let v_settled_29=Cell::new(U);
let v_firmware_30=Cell::new(U);
let v_connectionDetail_31=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_revision_24,c.get(this,S("reportRevision"))?);
store(&v_slx_25,c.get(this,S("isSlx"))?);
store(&v_slxMouse_26,c.get(this,S("isSlxMouse"))?);
store(&v_tx_27,c.get(this,S("txReport"))?);
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),{if c.truth(v_slx_25.get()){c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profile"))?}else{c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("liftOffDistance"))?}}])?)?;
if c.truth(v_slx_25.get()){{

let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("clickMode"))?])?)?;
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tmrActuation"))?])?)?;
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tmrMsp"))?])?)?;
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profileEnable"))?])?)?;
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pawLod"))?])?)?;
}}
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("wakeAll"))?])?)?;
if c.truth(B(!c.truth(v_slxMouse_26.get()))){{

let _=c.wait(c.method(this,S("write"),&[{if c.truth(v_slx_25.get()){v_tx_27.get()}else{c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("dongle"))?}},c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dongleInfo"))?])?)?;
}}
if c.truth(v_slx_25.get()){{

let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("indicatorColor"))?])?)?;
if c.truth(B(!c.truth(v_slxMouse_26.get()))){{

{let v_id_33=Cell::new(U);store(&v_id_33,D(0.0));'v_loop_32: while c.truth(B(c.cmp(v_id_33.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxCount"))?)<0.0)){c.step()?;'v_loop_32_next: {{

let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profileName"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_id_33.get()])])?])?)?;
let _=c.wait(c.method(this,S("write"),&[v_tx_27.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dongleLedData"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_id_33.get()])])?])?)?;
}}let _={let old=v_id_33.get();let new=c.add(old,D(1.0));store(&v_id_33,new);new};}}
}}
}}
c.assign(v_state_28,c.get(this,S("telemetry"))?);
let _=c.wait(c.method(this,S("waitFor"),&[c.func(v_callback_34,false,Some(this),&[v_revision_24,v_state_28]),D(1000.0)])?)?;
store(&v_settled_29,c.add(c.method(c.global("Date"),S("now"),&[])?,D(500.0)));
{let v_seen_36=c.slot(U);c.assign(v_seen_36,D(-c.num(D(1.0))));'v_loop_35: while c.truth({let left=B(!c.eq(c.val(v_seen_36),c.get(this,S("reportRevision"))?));if c.truth(left){B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_settled_29.get())<0.0)}else{left}}){c.step()?;'v_loop_35_next: {{

let _={c.assign(v_seen_36,c.get(this,S("reportRevision"))?)};
let _=c.wait(c.method(this,S("waitFor"),&[c.func(v_callback_37,false,Some(this),&[v_seen_36]),D(75.0)])?)?;
}}}}
if c.truth({let left=B(c.eq(c.get(c.val(v_state_28),S("dpi"))?,U));if !c.truth(left){B(c.eq(c.get(c.val(v_state_28),S("pollingRateHz"))?,U))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The "),c.method(this,S("displayName"),&[])?,S(" did not return its current settings. Make sure the mouse is on and close xpanel or other Finalmouse software.")])])?);
}}
store(&v_firmware_30,c.method(c.list(&[{if c.truth(c.get(c.val(v_state_28),S("mouseFirmware"))?){c.concat(&[S("Mouse "),c.get(c.val(v_state_28),S("mouseFirmware"))?,S("")])}else{Null}},{if c.truth(c.get(c.val(v_state_28),S("dongleRfFirmware"))?){c.concat(&[S("Dongle RF "),c.get(c.val(v_state_28),S("dongleRfFirmware"))?,S("")])}else{Null}},{if c.truth(c.get(c.val(v_state_28),S("dongleUsbFirmware"))?){c.concat(&[S("Dongle USB "),c.get(c.val(v_state_28),S("dongleUsbFirmware"))?,S("")])}else{Null}}]),S("filter"),&[c.func(v_callback_38,false,Some(this),&[])])?);
store(&v_connectionDetail_31,{if c.truth(v_slxMouse_26.get()){S("Wired USB")}else{c.method(c.method(c.list(&[S("2.4 GHz receiver"),{if c.truth(B(c.eq(c.get(c.val(v_state_28),S("rssiDbm"))?,U))){Null}else{c.concat(&[S(""),c.get(c.val(v_state_28),S("rssiDbm"))?,S(" dBm")])}}]),S("filter"),&[c.func(v_callback_40,false,Some(this),&[])])?,S("join"),&[S(" · ")])?}});
return Ok({let v_obj_42=c.obj(&[]);c.set(v_obj_42,S("brand"),S("Finalmouse"))?;
c.set(v_obj_42,S("name"),c.method(this,S("displayName"),&[])?)?;
c.set(v_obj_42,S("ui"),c.obj(&[(S("family"),{if c.truth(v_slx_25.get()){S("finalmouse-slx")}else{S("finalmouse-ulx")}}),
(S("defaultDisplayName"),{if c.truth(v_slx_25.get()){c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_SLX_DISPLAY_NAME")?}else{c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"FINALMOUSE_DISPLAY_NAME")?}}),
(S("hideUnsupportedPollingRates"),B(true)),
(S("forceShowBattery"),B(true)),
(S("pollingReadOnly"),{if c.truth(v_slx_25.get()){B(true)}else{U}}),
(S("hideMotionSync"),{if c.truth(v_slx_25.get()){B(true)}else{U}})]))?;
c.set(v_obj_42,S("batteryPercent"),{let left={let left=c.get(c.val(v_state_28),S("batterySoc"))?;if left.nil(){c.get(c.val(v_state_28),S("batteryPercent"))?}else{left}};if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("batteryVoltageMv"),{let left=c.get(c.val(v_state_28),S("batteryVoltageMv"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("batteryState"),{if c.truth(B(c.eq(c.get(c.val(v_state_28),S("chargingState"))?,D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(c.get(c.val(v_state_28),S("chargingState"))?,U))){S("Unknown")}else{S("Discharging")}}}})?;
c.set(v_obj_42,S("dpi"),c.get(c.val(v_state_28),S("dpi"))?)?;
c.set(v_obj_42,S("pollingRateHz"),c.get(c.val(v_state_28),S("pollingRateHz"))?)?;
c.set(v_obj_42,S("supportedPollingRates"),c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.get(this,S("supportedPollingRates"))?)?);v_v_43}))?;
c.set(v_obj_42,S("activeProfile"),Null)?;
c.set(v_obj_42,S("unitId"),{let left=c.get(c.val(v_state_28),S("mouseSerial"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("connectionType"),{if c.truth(v_slxMouse_26.get()){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_42,S("connectionDetail"),v_connectionDetail_31.get())?;
c.set(v_obj_42,S("motionSync"),{let left=c.get(c.val(v_state_28),S("motionSync"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("signalStrength"),{if c.truth(v_slxMouse_26.get()){Null}else{c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseSignalStrength")?,U,&[c.get(c.val(v_state_28),S("rssiDbm"))?,c.get(c.val(v_state_28),S("linkState"))?])?}})?;
c.copy(v_obj_42,c.method(this,S("liftOffStatus"),&[c.val(v_state_28),v_slx_25.get()])?)?;
c.set(v_obj_42,S("finalmouseIsSlx"),v_slx_25.get())?;
c.set(v_obj_42,S("finalmouseIsSlxMouse"),v_slxMouse_26.get())?;
c.set(v_obj_42,S("finalmouseDongleLedMode"),{let left=c.get(c.val(v_state_28),S("dongleLedMode"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTournamentScrollMode"),{let left=c.get(c.val(v_state_28),S("tournamentScrollMode"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTournamentScrollTimeoutMs"),{let left=c.get(c.val(v_state_28),S("tournamentScrollTimeoutMs"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickModeL"),{let left=c.get(c.val(v_state_28),S("clickModeL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickModeR"),{let left=c.get(c.val(v_state_28),S("clickModeR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickReleaseL"),{let left=c.get(c.val(v_state_28),S("clickReleaseL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickReleaseR"),{let left=c.get(c.val(v_state_28),S("clickReleaseR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickIntentL"),{let left=c.get(c.val(v_state_28),S("clickIntentL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseClickIntentR"),{let left=c.get(c.val(v_state_28),S("clickIntentR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrThrL"),{let left=c.get(c.val(v_state_28),S("tmrThrL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrThrR"),{let left=c.get(c.val(v_state_28),S("tmrThrR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrHystL"),{let left=c.get(c.val(v_state_28),S("tmrHystL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrHystR"),{let left=c.get(c.val(v_state_28),S("tmrHystR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrRelL"),{let left=c.get(c.val(v_state_28),S("tmrRelL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrRelR"),{let left=c.get(c.val(v_state_28),S("tmrRelR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrMspL"),{let left=c.get(c.val(v_state_28),S("tmrMspL"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseTmrMspR"),{let left=c.get(c.val(v_state_28),S("tmrMspR"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmousePawLodMm"),{let left=c.get(c.val(v_state_28),S("pawLodMm"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmousePawLodCustom"),{let left=c.get(c.val(v_state_28),S("pawLodCustom"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseProfileCount"),{let left=c.get(c.val(v_state_28),S("profileCount"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseProfileActive"),{let left=c.get(c.val(v_state_28),S("profileActive"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseProfileEnabledMask"),{let left=c.get(c.val(v_state_28),S("profileEnabledMask"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseProfileNames"),{if c.truth(c.get(c.val(v_state_28),S("profileNames"))?){{let v_obj_44=c.obj(&[]);c.copy(v_obj_44,c.get(c.val(v_state_28),S("profileNames"))?)?;v_obj_44}}else{Null}})?;
c.set(v_obj_42,S("finalmouseIndicatorColor"),{if c.truth(c.get(c.val(v_state_28),S("indicatorColor"))?){{let v_obj_45=c.obj(&[]);c.copy(v_obj_45,c.get(c.val(v_state_28),S("indicatorColor"))?)?;v_obj_45}}else{Null}})?;
c.set(v_obj_42,S("finalmouseLedBrightness"),{let left=c.get(c.val(v_state_28),S("ledBrightness"))?;if left.nil(){Null}else{left}})?;
c.set(v_obj_42,S("finalmouseProfileLeds"),{if c.truth(c.get(c.val(v_state_28),S("profileLeds"))?){{let v_obj_46=c.obj(&[]);c.copy(v_obj_46,c.get(c.val(v_state_28),S("profileLeds"))?)?;v_obj_46}}else{Null}})?;
c.set(v_obj_42,S("finalmousePairing"),{if c.truth(c.get(c.val(v_state_28),S("pairingState"))?){{let v_obj_47=c.obj(&[]);c.copy(v_obj_47,c.get(c.val(v_state_28),S("pairingState"))?)?;v_obj_47}}else{Null}})?;
c.set(v_obj_42,S("firmware"),v_firmware_30.get())?;v_obj_42});
}
Ok(U)
}
// FinalmouseHidClient_liftOffStatus @ 211
fn v_FinalmouseHidClient_liftOffStatus_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_49=Cell::new(U);
let v_slx_50=Cell::new(U);
store(&v_state_49,arg(args,0));
store(&v_slx_50,arg(args,1));
{

if c.truth({let left=v_slx_50.get();if c.truth(left){B(!c.eq(c.get(v_state_49.get(),S("pawLodMm"))?,U))}else{left}}){{
let v_mm_51=Cell::new(U);
store(&v_mm_51,c.get(v_state_49.get(),S("pawLodMm"))?);
if c.truth(B(c.eq(c.get(v_state_49.get(),S("pawLodCustom"))?,B(true)))){{
let v_raw_52=Cell::new(U);
store(&v_raw_52,{let left=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmousePawLodMmToRaw")?,U,&[v_mm_51.get()])?;if left.nil(){c.method(c.global("Math"),S("round"),&[D(c.num(v_mm_51.get())*c.num(D(10.0)))])?}else{left}});
return Ok(c.obj(&[(S("liftOffDistance"),{if c.truth(B(c.cmp(v_mm_51.get(),D(1.0))<0.0)){S("Low")}else{{if c.truth(B(c.cmp(v_mm_51.get(),D(1.5))<0.0)){S("Medium")}else{S("High")}}}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("Medium"),S("High")])),
(S("liftOffScale"),c.obj(&[(S("value"),v_raw_52.get()),
(S("min"),D(7.0)),
(S("max"),D(17.0)),
(S("millimetres"),v_mm_51.get()),
(S("minMillimetres"),D(0.7)),
(S("maxMillimetres"),D(1.7))]))]));
}}
return Ok(c.obj(&[(S("liftOffDistance"),{if c.truth(B(c.cmp(v_mm_51.get(),D(1.0))<=0.0)){S("Medium")}else{S("High")}}),
(S("supportedLiftOffDistances"),c.list(&[S("Medium"),S("High")])),
(S("liftOffScale"),Null)]));
}}
return Ok(c.obj(&[(S("liftOffDistance"),{if c.truth(B(c.eq(c.get(v_state_49.get(),S("liftOffDistanceMm"))?,D(1.0)))){S("Medium")}else{{if c.truth(B(c.eq(c.get(v_state_49.get(),S("liftOffDistanceMm"))?,D(2.0)))){S("High")}else{Null}}}}),
(S("supportedLiftOffDistances"),c.list(&[S("Medium"),S("High")])),
(S("liftOffScale"),Null)]));
}
Ok(U)
}
// FinalmouseHidClient_setDpi @ 241
fn v_FinalmouseHidClient_setDpi_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_54=Cell::new(U);
store(&v_dpi_54,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_54.get()])?));if !c.truth(left){B(c.cmp(v_dpi_54.get(),c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_54.get(),c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"DPI_MAX")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("displayName"),&[])?,S(" DPI must be between 50 and 26,000.")])])?);}
let _=c.wait(c.method(this,S("writeU16"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dpi"))?,v_dpi_54.get()])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("dpi");c.set(obj,key,v_dpi_54.get())?};
return Ok(v_dpi_54.get());
}
Ok(U)
}
// FinalmouseHidClient_setPollingRate @ 248
fn v_FinalmouseHidClient_setPollingRate_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_56=Cell::new(U);
store(&v_pollingRateHz_56,arg(args,0));
{
let v_supported_57=Cell::new(U);
store(&v_supported_57,c.get(this,S("supportedPollingRates"))?);
if c.truth(B(!c.truth(c.method(v_supported_57.get(),S("includes"),&[v_pollingRateHz_56.get()])?))){return Err(c.new_(c.global("Error"),&[S("This Finalmouse dongle has no adjustable polling rate.")])?);}
let _=c.wait(c.method(this,S("writeU16"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pollingRate"))?,v_pollingRateHz_56.get()])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("pollingRateHz");c.set(obj,key,v_pollingRateHz_56.get())?};
return Ok(v_pollingRateHz_56.get());
}
Ok(U)
}
// FinalmouseHidClient_supportedPollingRates @ 262
fn v_FinalmouseHidClient_supportedPollingRates_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("isSlx"))?){c.list(&[])}else{c.load("m_drivers_finalmouse_hid",super::m_drivers_finalmouse_hid::init,"POLLING_RATES")?}});
}
Ok(U)
}
// FinalmouseHidClient_setMotionSync @ 265
fn v_FinalmouseHidClient_setMotionSync_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_60=Cell::new(U);
store(&v_enabled_60,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("motionSync"))?,c.new_(c.global("Uint8Array"),&[c.list(&[{if c.truth(v_enabled_60.get()){D(1.0)}else{D(0.0)}}])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("motionSync");c.set(obj,key,v_enabled_60.get())?};
return Ok(v_enabled_60.get());
}
Ok(U)
}
// FinalmouseHidClient_setLiftOffDistance @ 270
fn v_FinalmouseHidClient_setLiftOffDistance_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_62=Cell::new(U);
store(&v_value_62,arg(args,0));
{
let v_millimeters_63=Cell::new(U);
store(&v_millimeters_63,{if c.truth(B(c.eq(v_value_62.get(),S("Medium")))){D(1.0)}else{{if c.truth(B(c.eq(v_value_62.get(),S("High")))){D(2.0)}else{Null}}}});
if c.truth(B(c.eq(v_millimeters_63.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("displayName"),&[])?,S(" lift-off distance must be 1 mm or 2 mm.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("liftOffDistance"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_millimeters_63.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("liftOffDistanceMm");c.set(obj,key,v_millimeters_63.get())?};
return Ok(v_value_62.get());
}
Ok(U)
}
// FinalmouseHidClient_setDongleLedMode @ 278
fn v_FinalmouseHidClient_setDongleLedMode_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_65=Cell::new(U);
store(&v_mode_65,arg(args,0));
{
let v_allowed_66=Cell::new(U);
store(&v_allowed_66,{if c.truth(c.get(this,S("isSlx"))?){c.list(&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("off"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("battery"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("custom"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("tmrDs"))?])}else{c.list(&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("off"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("battery"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_INDICATOR_MODE")?,S("custom"))?])}});
if c.truth(B(!c.truth(c.method(v_allowed_66.get(),S("includes"),&[v_mode_65.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Finalmouse dongle LED mode.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dongleLed"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_mode_65.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("dongleLedMode");c.set(obj,key,v_mode_65.get())?};
return Ok(v_mode_65.get());
}
Ok(U)
}
// FinalmouseHidClient_setTournamentScrollMode @ 297
fn v_FinalmouseHidClient_setTournamentScrollMode_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_68=Cell::new(U);
store(&v_mode_68,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(0.0),D(1.0),D(2.0),D(3.0)]),S("includes"),&[v_mode_68.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Finalmouse tournament scroll mode.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tournamentScrollMode"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_mode_68.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tournamentScrollMode");c.set(obj,key,v_mode_68.get())?};
return Ok(v_mode_68.get());
}
Ok(U)
}
// FinalmouseHidClient_setTournamentScrollTimeout @ 304
fn v_FinalmouseHidClient_setTournamentScrollTimeout_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_70=Cell::new(U);
store(&v_milliseconds_70,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.list(&[D(100.0),D(500.0),D(1000.0),D(1500.0)]),S("includes"),&[v_milliseconds_70.get()])?))){return Err(c.new_(c.global("Error"),&[S("Unsupported Finalmouse tournament scroll timeout.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tournamentScrollTimeout"))?,c.new_(c.global("Uint8Array"),&[c.list(&[D(c.num(v_milliseconds_70.get())/c.num(D(100.0)))])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tournamentScrollTimeoutMs");c.set(obj,key,v_milliseconds_70.get())?};
return Ok(v_milliseconds_70.get());
}
Ok(U)
}
// FinalmouseHidClient_setLiftOffScale @ 316
fn v_FinalmouseHidClient_setLiftOffScale_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_72=Cell::new(U);
store(&v_code_72,arg(args,0));
{

let _=c.method(this,S("requireSlx"),&[S("Custom lift-off")])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_code_72.get()])?));if !c.truth(left){B(c.cmp(v_code_72.get(),D(7.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_code_72.get(),D(17.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse custom lift-off code must be 7-17 (0.7-1.7 mm).")])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pawLod"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_code_72.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("pawLodMm");c.set(obj,key,D(c.num(v_code_72.get())/c.num(D(10.0))))?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("pawLodCustom");c.set(obj,key,B(true))?};
return Ok(v_code_72.get());
}
Ok(U)
}
// FinalmouseHidClient_setPawLodMm @ 327
fn v_FinalmouseHidClient_setPawLodMm_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mm_74=Cell::new(U);
store(&v_mm_74,arg(args,0));
{
let v_raw_75=Cell::new(U);
let _=c.method(this,S("requireSlx"),&[S("Custom lift-off")])?;
store(&v_raw_75,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmousePawLodMmToRaw")?,U,&[v_mm_74.get()])?);
if c.truth(B(c.eq(v_raw_75.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Finalmouse PAW lift-off must be 1, 2, or a 0.7-1.7 mm step.")])?);}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pawLod"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_raw_75.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("pawLodMm");c.set(obj,key,{let left=c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmousePawLodRawToMm")?,U,&[v_raw_75.get()])?;if left.nil(){v_mm_74.get()}else{left}})?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("pawLodCustom");c.set(obj,key,B(c.cmp(v_raw_75.get(),D(7.0))>=0.0))?};
return Ok(c.get(c.get(this,S("telemetry"))?,S("pawLodMm"))?);
}
Ok(U)
}
// FinalmouseHidClient_setClickMode @ 342
fn v_FinalmouseHidClient_setClickMode_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_modeL_77=Cell::new(U);
let v_modeR_78=Cell::new(U);
let v_relL_79=Cell::new(U);
let v_relR_80=Cell::new(U);
let v_intL_81=Cell::new(U);
let v_intR_82=Cell::new(U);
store(&v_modeL_77,arg(args,0));
store(&v_modeR_78,arg(args,1));
store(&v_relL_79,arg(args,2));
store(&v_relR_80,arg(args,3));
store(&v_intL_81,arg(args,4));
store(&v_intR_82,arg(args,5));
{

let _=c.method(this,S("requireSlx"),&[S("Click mode")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("clickMode"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseClickMode")?,U,&[v_modeR_78.get(),v_modeL_77.get(),v_relR_80.get(),v_relL_79.get(),v_intR_82.get(),v_intL_81.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickModeL");c.set(obj,key,v_modeL_77.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickModeR");c.set(obj,key,v_modeR_78.get())?};
if c.truth({let left=B(!c.eq(v_relL_79.get(),U));if c.truth(left){B(!c.eq(v_relR_80.get(),U))}else{left}}){{

let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickReleaseL");c.set(obj,key,v_relL_79.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickReleaseR");c.set(obj,key,v_relR_80.get())?};
}}
if c.truth({let left=B(!c.eq(v_intL_81.get(),U));if c.truth(left){B(!c.eq(v_intR_82.get(),U))}else{left}}){{

let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickIntentL");c.set(obj,key,v_intL_81.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("clickIntentR");c.set(obj,key,v_intR_82.get())?};
}}
}
Ok(U)
}
// FinalmouseHidClient_setTmrActuation @ 360
fn v_FinalmouseHidClient_setTmrActuation_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_actuationMmL_84=Cell::new(U);
let v_actuationMmR_85=Cell::new(U);
let v_rtUmL_86=Cell::new(U);
let v_rtUmR_87=Cell::new(U);
let v_relUmL_88=Cell::new(U);
let v_relUmR_89=Cell::new(U);
store(&v_actuationMmL_84,arg(args,0));
store(&v_actuationMmR_85,arg(args,1));
store(&v_rtUmL_86,arg(args,2));
store(&v_rtUmR_87,arg(args,3));
store(&v_relUmL_88,arg(args,4));
store(&v_relUmR_89,arg(args,5));
{
let v_thrL_90=Cell::new(U);
let v_thrR_91=Cell::new(U);
let _=c.method(this,S("requireSlx"),&[S("TMR actuation")])?;
store(&v_thrL_90,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseActuationMmToSteps")?,U,&[v_actuationMmL_84.get()])?);
store(&v_thrR_91,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"finalmouseActuationMmToSteps")?,U,&[v_actuationMmR_85.get()])?);
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tmrActuation"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseTmrActuation")?,U,&[v_thrR_91.get(),v_thrL_90.get(),v_rtUmR_87.get(),v_rtUmL_86.get(),v_relUmR_89.get(),v_relUmL_88.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrThrL");c.set(obj,key,v_thrL_90.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrThrR");c.set(obj,key,v_thrR_91.get())?};
if c.truth({let left=B(!c.eq(v_rtUmL_86.get(),U));if c.truth(left){B(!c.eq(v_rtUmR_87.get(),U))}else{left}}){{

let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrHystL");c.set(obj,key,v_rtUmL_86.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrHystR");c.set(obj,key,v_rtUmR_87.get())?};
}}
if c.truth({let left=B(!c.eq(v_relUmL_88.get(),U));if c.truth(left){B(!c.eq(v_relUmR_89.get(),U))}else{left}}){{

let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrRelL");c.set(obj,key,v_relUmL_88.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrRelR");c.set(obj,key,v_relUmR_89.get())?};
}}
}
Ok(U)
}
// FinalmouseHidClient_setTmrMsp @ 377
fn v_FinalmouseHidClient_setTmrMsp_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mspUmL_93=Cell::new(U);
let v_mspUmR_94=Cell::new(U);
store(&v_mspUmL_93,arg(args,0));
store(&v_mspUmR_94,arg(args,1));
{

let _=c.method(this,S("requireSlx"),&[S("TMR calibration reference")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("tmrMsp"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseTmrMsp")?,U,&[v_mspUmR_94.get(),v_mspUmL_93.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrMspL");c.set(obj,key,v_mspUmL_93.get())?};
let _={let obj=c.get(this,S("telemetry"))?;let key=S("tmrMspR");c.set(obj,key,v_mspUmR_94.get())?};
}
Ok(U)
}
// FinalmouseHidClient_setActiveProfile @ 384
fn v_FinalmouseHidClient_setActiveProfile_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_96=Cell::new(U);
store(&v_index_96,arg(args,0));
{
let v_count_97=Cell::new(U);
let _=c.method(this,S("requireSlx"),&[S("Profiles")])?;
store(&v_count_97,{let left=c.get(c.get(this,S("telemetry"))?,S("profileCount"))?;if left.nil(){c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxCount"))?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_96.get()])?));if !c.truth(left){B(c.cmp(v_index_96.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_96.get(),v_count_97.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Finalmouse profile index must be 0-"),D(c.num(v_count_97.get())-c.num(D(1.0))),S(".")])])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profile"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_index_96.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("profileActive");c.set(obj,key,v_index_96.get())?};
return Ok(v_index_96.get());
}
Ok(U)
}
// FinalmouseHidClient_setProfileData @ 395
fn v_FinalmouseHidClient_setProfileData_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_99=Cell::new(U);
let v_data_100=Cell::new(U);
store(&v_index_99,arg(args,0));
store(&v_data_100,arg(args,1));
{

let _=c.method(this,S("requireSlx"),&[S("Profiles")])?;
let _=c.method(this,S("assertProfileIndex"),&[v_index_99.get()])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profileData"))?,c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_101=Vec::new();v_v_101.push(D((c.int(v_index_99.get())&c.int(D(255.0)))as f64));v_v_101.extend(c.items(c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseProfileData")?,U,&[v_data_100.get()])?)?);v_v_101})])?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_setProfileName @ 401
fn v_FinalmouseHidClient_setProfileName_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_103=Cell::new(U);
let v_name_104=Cell::new(U);
store(&v_index_103,arg(args,0));
store(&v_name_104,arg(args,1));
{

let _=c.method(this,S("requireSlx"),&[S("Profiles")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profileName"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseProfileName")?,U,&[v_index_103.get(),v_name_104.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("profileNames");c.set(obj,key,{let v_obj_105=c.obj(&[]);c.copy(v_obj_105,c.get(c.get(this,S("telemetry"))?,S("profileNames"))?)?;
c.set(v_obj_105,v_index_103.get(),v_name_104.get())?;v_obj_105})?};
return Ok(v_name_104.get());
}
Ok(U)
}
// FinalmouseHidClient_setProfileEnabled @ 408
fn v_FinalmouseHidClient_setProfileEnabled_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_107=Cell::new(U);
let v_enabled_108=Cell::new(U);
store(&v_index_107,arg(args,0));
store(&v_enabled_108,arg(args,1));
{

let _=c.method(this,S("requireSlx"),&[S("Profiles")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("profileEnable"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseProfileEnable")?,U,&[v_index_107.get(),v_enabled_108.get()])?])?)?;
return Ok(v_enabled_108.get());
}
Ok(U)
}
// FinalmouseHidClient_setDongleLedData @ 414
fn v_FinalmouseHidClient_setDongleLedData_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_led_110=Cell::new(U);
store(&v_led_110,arg(args,0));
{

let _=c.method(this,S("requireSlx"),&[S("Profiles")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("dongleLedData"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseDongleLedData")?,U,&[v_led_110.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("profileLeds");c.set(obj,key,{let v_obj_111=c.obj(&[]);c.copy(v_obj_111,c.get(c.get(this,S("telemetry"))?,S("profileLeds"))?)?;
c.set(v_obj_111,c.get(v_led_110.get(),S("id"))?,v_led_110.get())?;v_obj_111})?};
}
Ok(U)
}
// FinalmouseHidClient_setIndicatorColor @ 420
fn v_FinalmouseHidClient_setIndicatorColor_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_113=Cell::new(U);
let v_g_114=Cell::new(U);
let v_b_115=Cell::new(U);
store(&v_r_113,arg(args,0));
store(&v_g_114,arg(args,1));
store(&v_b_115,arg(args,2));
{

let _=c.method(this,S("requireSlx"),&[S("Indicator colour")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("indicatorColor"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmouseIndicatorColor")?,U,&[v_r_113.get(),v_g_114.get(),v_b_115.get()])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("indicatorColor");c.set(obj,key,c.obj(&[(S("r"),v_r_113.get()),
(S("g"),v_g_114.get()),
(S("b"),v_b_115.get())]))?};
}
Ok(U)
}
// FinalmouseHidClient_setLedBrightness @ 426
fn v_FinalmouseHidClient_setLedBrightness_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_brightness_117=Cell::new(U);
store(&v_brightness_117,arg(args,0));
{

let _=c.method(this,S("requireSlx"),&[S("LED brightness")])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_brightness_117.get()])?));if !c.truth(left){B(c.cmp(v_brightness_117.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_brightness_117.get(),D(255.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Finalmouse LED brightness must be 0-255.")])?);
}}
let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("ledBrightness"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_brightness_117.get()])])?])?)?;
let _={let obj=c.get(this,S("telemetry"))?;let key=S("ledBrightness");c.set(obj,key,v_brightness_117.get())?};
return Ok(v_brightness_117.get());
}
Ok(U)
}
// FinalmouseHidClient_requestPairing @ 436
fn v_FinalmouseHidClient_requestPairing_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireSlx"),&[S("Pairing")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slx"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pairingGet"))?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_setPairing @ 441
fn v_FinalmouseHidClient_setPairing_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pairingKey_120=Cell::new(U);
store(&v_pairingKey_120,arg(args,0));
{

let _=c.method(this,S("requireSlx"),&[S("Pairing")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slx"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pairingSet"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmousePairingSet")?,U,&[v_pairingKey_120.get()])?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_clearPairing @ 446
fn v_FinalmouseHidClient_clearPairing_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(this,S("requireSlx"),&[S("Pairing")])?;
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slx"))?,c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("pairingClear"))?,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"encodeFinalmousePairingClear")?,U,&[])?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_reboot @ 451
fn v_FinalmouseHidClient_reboot_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reportId_123=Cell::new(U);
store(&v_reportId_123,{if c.truth(c.get(this,S("isSlx"))?){c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("slx"))?}else{c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_REPORT")?,S("dongle"))?}});
let _=c.wait(c.method(this,S("write"),&[v_reportId_123.get(),c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_COMMAND")?,S("nrfReset"))?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_requireSlx @ 455
fn v_FinalmouseHidClient_requireSlx_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_setting_125=Cell::new(U);
store(&v_setting_125,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("isSlx"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_setting_125.get(),S(" needs a Starlight X dongle.")])])?);}
}
Ok(U)
}
// FinalmouseHidClient_assertProfileIndex @ 459
fn v_FinalmouseHidClient_assertProfileIndex_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_127=Cell::new(U);
store(&v_index_127,arg(args,0));
{
let v_count_128=Cell::new(U);
store(&v_count_128,{let left=c.get(c.get(this,S("telemetry"))?,S("profileCount"))?;if left.nil(){c.get(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"FINALMOUSE_PROFILE")?,S("maxCount"))?}else{left}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_index_127.get()])?));if !c.truth(left){B(c.cmp(v_index_127.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_index_127.get(),v_count_128.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Finalmouse profile index must be 0-"),D(c.num(v_count_128.get())-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// FinalmouseHidClient_writeU16 @ 465
fn v_FinalmouseHidClient_writeU16_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_130=Cell::new(U);
let v_value_131=Cell::new(U);
store(&v_command_130,arg(args,0));
store(&v_value_131,arg(args,1));
{

let _=c.wait(c.method(this,S("write"),&[c.get(this,S("txReport"))?,v_command_130.get(),c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_value_131.get())&c.int(D(255.0)))as f64),D((c.int(v_value_131.get())>>(c.int(D(8.0))&31))as f64)])])?])?)?;
}
Ok(U)
}
// FinalmouseHidClient_write @ 468
fn v_FinalmouseHidClient_write_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_133=Cell::new(U);
let v_command_134=Cell::new(U);
let v_payload_135=Cell::new(U);
store(&v_reportId_133,arg(args,0));
store(&v_command_134,arg(args,1));
let v_v_136=arg(args,2);store(&v_payload_135,if v_v_136.undef(){c.new_(c.global("Uint8Array"),&[D(0.0)])?}else{v_v_136});
{
let v_report_137=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_report_137,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"buildFinalmouseReport")?,U,&[v_command_134.get(),v_payload_135.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[v_reportId_133.get(),c.get(v_report_137.get(),S("buffer"))?])?)?;
}
Ok(U)
}
// callback @ 477
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_145=caps[0];
let v_check_144=caps[1];
let v_resolve_142=caps[2];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_145)])?;
let _=c.method(c.get(this,S("reportWaiters"))?,S("delete"),&[c.val(v_check_144)])?;
let _=c.call(c.val(v_resolve_142),U,&[])?;
}
Ok(U)
}
// callback @ 482
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_139=caps[0];
let v_finish_143=caps[1];


{

if c.truth(c.call(c.val(v_done_139),U,&[])?){let _=c.call(c.val(v_finish_143),U,&[])?;}
}
Ok(U)
}
// callback @ 476
fn v_callback_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_done_139=caps[0];
let v_timeoutMs_140=caps[1];
let v_resolve_142=c.slot(U);
c.assign(v_resolve_142,arg(args,0));
{
let v_finish_143=c.slot(U);
let v_check_144=c.slot(U);
let v_timer_145=c.slot(U);
c.assign(v_finish_143,c.func(v_callback_146,false,Some(this),&[v_timer_145,v_check_144,v_resolve_142]));
c.assign(v_check_144,c.func(v_callback_147,false,Some(this),&[v_done_139,v_finish_143]));
c.assign(v_timer_145,c.call(c.global("setTimeout"),U,&[c.val(v_finish_143),c.val(v_timeoutMs_140)])?);
let _=c.method(c.get(this,S("reportWaiters"))?,S("add"),&[c.val(v_check_144)])?;
}
Ok(U)
}
// FinalmouseHidClient_waitFor @ 473
fn v_FinalmouseHidClient_waitFor_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_done_139=c.slot(U);
let v_timeoutMs_140=c.slot(U);
c.assign(v_done_139,arg(args,0));
c.assign(v_timeoutMs_140,arg(args,1));
{

if c.truth(c.call(c.val(v_done_139),U,&[])?){return Ok(U);}
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_141,false,Some(this),&[v_done_139,v_timeoutMs_140])])?)?;
}
Ok(U)
}
// callback @ 15
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_150=Cell::new(U);
store(&v_event_150,arg(args,0));
{
let v_bytes_151=Cell::new(U);
let v_update_152=Cell::new(U);
let v_profileNames_153=Cell::new(U);
let v_profileLeds_154=Cell::new(U);
let v_rest_155=Cell::new(U);
store(&v_bytes_151,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_150.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_150.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_150.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_150.get(),S("data"))?,S("byteLength"))?)])?])?);
store(&v_update_152,c.call(c.load("m_finalmouse_index",super::m_finalmouse_index::init,"decodeFinalmouseReport")?,U,&[c.get(v_event_150.get(),S("reportId"))?,v_bytes_151.get()])?);
if c.truth(B(!c.truth(v_update_152.get()))){return Ok(U);}
let v_v_156=v_update_152.get();store(&v_profileNames_153,c.get(v_v_156,S("profileNames"))?);store(&v_profileLeds_154,c.get(v_v_156,S("profileLeds"))?);store(&v_rest_155,c.except(v_v_156,&[S("profileNames"),S("profileLeds")])?);
let _=c.method(c.global("Object"),S("assign"),&[c.get(this,S("telemetry"))?,v_rest_155.get()])?;
if c.truth(v_profileNames_153.get()){let _={let obj=c.get(this,S("telemetry"))?;let key=S("profileNames");c.set(obj,key,{let v_obj_157=c.obj(&[]);c.copy(v_obj_157,c.get(c.get(this,S("telemetry"))?,S("profileNames"))?)?;
c.copy(v_obj_157,v_profileNames_153.get())?;v_obj_157})?};}
if c.truth(v_profileLeds_154.get()){let _={let obj=c.get(this,S("telemetry"))?;let key=S("profileLeds");c.set(obj,key,{let v_obj_158=c.obj(&[]);c.copy(v_obj_158,c.get(c.get(this,S("telemetry"))?,S("profileLeds"))?)?;
c.copy(v_obj_158,v_profileLeds_154.get())?;v_obj_158})?};}
let _={let obj=this;let key=S("reportRevision");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
{'v_loop_159: for elem in c.items(c.list(&{let mut v_v_161=Vec::new();v_v_161.extend(c.items(c.get(this,S("reportWaiters"))?)?);v_v_161}))?{c.step()?;let v_finish_160=Cell::new(U);store(&v_finish_160,elem);'v_loop_159_next: {let _=c.call(v_finish_160.get(),U,&[])?;}}}
}
Ok(U)
}
// FinalmouseHidClient_fields @ 0
fn v_FinalmouseHidClient_fields_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("telemetry");c.set(obj,key,c.obj(&[]))?};
let _={let obj=this;let key=S("reportRevision");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("listenerAttached");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("reportWaiters");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_149,false,Some(this),&[]))?};
}
Ok(U)
}
