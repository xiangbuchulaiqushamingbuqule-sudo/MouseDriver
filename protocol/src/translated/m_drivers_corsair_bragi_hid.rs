// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/corsair/bragi-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_corsair_bragi_hid","pickSlot",c.func(v_pickSlot_1,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","identityOnly",c.func(v_identityOnly_3,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","assertDpiInRange",c.func(v_assertDpiInRange_6,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","resolveBrightnessTarget",c.func(v_resolveBrightnessTarget_9,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","buildLightingZones",c.func(v_buildLightingZones_13,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","buildUpdatedLayer",c.func(v_buildUpdatedLayer_56,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","bytesEqual",c.func(v_bytesEqual_81,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","hasCommandCollection",c.func(v_hasCommandCollection_86,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","hex",c.func(v_hex_90,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","delay",c.func(v_delay_93,false,None,&[]));
c.define("m_drivers_corsair_bragi_hid","REPLY_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_corsair_bragi_hid","REPLY_POLL_MS",D(5.0));
c.define("m_drivers_corsair_bragi_hid","ONBOARD_CACHE_MS",D(60000.0));
c.define("m_drivers_corsair_bragi_hid","ONBOARD_RETRY_MS",D(5000.0));
c.define("m_drivers_corsair_bragi_hid","ONBOARD_MODE_SWITCH_ATTEMPTS",D(2.0));
c.define("m_drivers_corsair_bragi_hid","RESOURCE_CLOSE_ATTEMPTS",D(2.0));
c.define("m_drivers_corsair_bragi_hid","HARDWARE_RELOAD_DELAY_MS",D(30.0));
c.define("m_drivers_corsair_bragi_hid","SUPPORTED_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_drivers_corsair_bragi_hid","SUPPORTED_LIFT_OFF_DISTANCES",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_corsair_bragi_hid","LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Spectrum")]));
c.define("m_drivers_corsair_bragi_hid","SIDE_KEYPAD_MODES",c.list(&[S("Off"),S("Static")]));
c.define("m_drivers_corsair_bragi_hid","SIDE_KEYPAD_LED_ID",D(3.0));
c.define("m_drivers_corsair_bragi_hid","DPI_OPTION_STEP",D(50.0));
c.define("m_drivers_corsair_bragi_hid","MAX_ONBOARD_RESOURCE_BYTES",D(4096.0));
c.define("m_drivers_corsair_bragi_hid","CorsairBragiHidClient",{let class=c.class("CorsairBragiHidClient",U,c.func(v_CorsairBragiHidClient_fields_524,false,None,&[]),c.func(v_CorsairBragiHidClient_constructor_97,false,None,&[]),&[(true,false,"isSupported",c.func(v_CorsairBragiHidClient_isSupported_104,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_CorsairBragiHidClient_pollIntervalMs_106,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_CorsairBragiHidClient_getDpiOptions_107,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_CorsairBragiHidClient_getSupportedPollingRates_113,false,None,&[])),
(false,false,"startNotifications",c.func(v_CorsairBragiHidClient_startNotifications_115,true,None,&[])),
(false,true,"packetSize",c.func(v_CorsairBragiHidClient_packetSize_117,false,None,&[])),
(false,false,"open",c.func(v_CorsairBragiHidClient_open_119,true,None,&[])),
(false,false,"close",c.func(v_CorsairBragiHidClient_close_122,true,None,&[])),
(false,false,"readStatus",c.func(v_CorsairBragiHidClient_readStatus_123,true,None,&[])),
(false,false,"setDpi",c.func(v_CorsairBragiHidClient_setDpi_125,true,None,&[])),
(false,false,"writeDpiStage",c.func(v_CorsairBragiHidClient_writeDpiStage_139,true,None,&[])),
(false,false,"storeResource",c.func(v_CorsairBragiHidClient_storeResource_172,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_CorsairBragiHidClient_setAngleSnapping_186,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_CorsairBragiHidClient_setLiftOffDistance_193,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_CorsairBragiHidClient_setActiveDpiStage_200,true,None,&[])),
(false,false,"setLighting",c.func(v_CorsairBragiHidClient_setLighting_216,true,None,&[])),
(false,false,"stripProfileIndicatorOverride",c.func(v_CorsairBragiHidClient_stripProfileIndicatorOverride_274,true,None,&[])),
(false,false,"restoreProfileSettingsBackup",c.func(v_CorsairBragiHidClient_restoreProfileSettingsBackup_280,true,None,&[])),
(false,false,"writeBrightness",c.func(v_CorsairBragiHidClient_writeBrightness_284,true,None,&[])),
(false,false,"reloadHardwareMode",c.func(v_CorsairBragiHidClient_reloadHardwareMode_291,true,None,&[])),
(false,false,"paintDirectSideLed",c.func(v_CorsairBragiHidClient_paintDirectSideLed_298,true,None,&[])),
(false,false,"readStatusDirect",c.func(v_CorsairBragiHidClient_readStatusDirect_308,true,None,&[])),
(false,false,"readOnboardProfileFor",c.func(v_CorsairBragiHidClient_readOnboardProfileFor_391,true,None,&[])),
(false,false,"withSoftwareMode",c.func(v_CorsairBragiHidClient_withSoftwareMode_407,true,None,&[])),
(false,false,"restoreHardwareMode",c.func(v_CorsairBragiHidClient_restoreHardwareMode_410,true,None,&[])),
(false,false,"reconcileOwedMode",c.func(v_CorsairBragiHidClient_reconcileOwedMode_414,true,None,&[])),
(false,false,"softwareModeMessage",c.func(v_CorsairBragiHidClient_softwareModeMessage_417,false,None,&[])),
(false,false,"readOnboardProfile",c.func(v_CorsairBragiHidClient_readOnboardProfile_419,true,None,&[])),
(false,false,"writeResource",c.func(v_CorsairBragiHidClient_writeResource_441,true,None,&[])),
(false,false,"readResource",c.func(v_CorsairBragiHidClient_readResource_449,true,None,&[])),
(false,false,"readOpenHandle",c.func(v_CorsairBragiHidClient_readOpenHandle_458,true,None,&[])),
(false,false,"closeResource",c.func(v_CorsairBragiHidClient_closeResource_470,true,None,&[])),
(false,false,"requireWritable",c.func(v_CorsairBragiHidClient_requireWritable_479,false,None,&[])),
(false,false,"writesFor",c.func(v_CorsairBragiHidClient_writesFor_483,false,None,&[])),
(false,false,"sendWrite",c.func(v_CorsairBragiHidClient_sendWrite_487,true,None,&[])),
(false,false,"assertReturnedToHardwareMode",c.func(v_CorsairBragiHidClient_assertReturnedToHardwareMode_491,false,None,&[])),
(false,false,"ensureHardwareMode",c.func(v_CorsairBragiHidClient_ensureHardwareMode_493,true,None,&[])),
(false,false,"value",c.func(v_CorsairBragiHidClient_value_496,true,None,&[])),
(false,false,"get",c.func(v_CorsairBragiHidClient_get_502,true,None,&[])),
(false,false,"set",c.func(v_CorsairBragiHidClient_set_505,true,None,&[])),
(false,false,"exchange",c.func(v_CorsairBragiHidClient_exchange_508,true,None,&[])),
(false,false,"run",c.func(v_CorsairBragiHidClient_run_519,true,None,&[]))]);class});
Ok(U)
}
// pickSlot @ 1087
fn v_pickSlot_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_connected_2=Cell::new(U);
store(&v_connected_2,arg(args,0));
{

if c.truth(B(c.eq(v_connected_2.get(),Null))){return Ok(D(1.0));}
return Ok({let left=c.get(v_connected_2.get(),D(0.0))?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// identityOnly @ 1093
fn v_identityOnly_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_4=Cell::new(U);
let v_note_5=Cell::new(U);
store(&v_name_4,arg(args,0));
store(&v_note_5,arg(args,1));
{

return Ok(c.obj(&[(S("brand"),S("Corsair")),
(S("name"),v_name_4.get()),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),v_name_4.get()),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[])),
(S("ui"),c.obj(&[(S("family"),S("corsair-bragi")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("defaultDisplayName"),c.concat(&[S("Corsair "),v_name_4.get(),S("")])),
(S("statusNote"),v_note_5.get())]))]));
}
Ok(U)
}
// assertDpiInRange @ 1109
fn v_assertDpiInRange_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_7=Cell::new(U);
let v_mouse_8=Cell::new(U);
store(&v_dpi_7,arg(args,0));
store(&v_mouse_8,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_7.get()])?));if !c.truth(left){B(c.cmp(v_dpi_7.get(),c.get(v_mouse_8.get(),S("dpiMin"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_7.get(),c.get(v_mouse_8.get(),S("dpiMax"))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair DPI must be "),c.get(v_mouse_8.get(),S("dpiMin"))?,S("–"),c.method(c.get(v_mouse_8.get(),S("dpiMax"))?,S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}
Ok(U)
}
// resolveBrightnessTarget @ 1120
fn v_resolveBrightnessTarget_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_10=Cell::new(U);
let v_lastBrightness_11=Cell::new(U);
let v_lastNonZeroBrightness_12=Cell::new(U);
store(&v_next_10,arg(args,0));
store(&v_lastBrightness_11,arg(args,1));
store(&v_lastNonZeroBrightness_12,arg(args,2));
{

if c.truth({let left=B(!c.loose(c.get(v_next_10.get(),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(v_next_10.get(),S("brightness"))?,v_lastBrightness_11.get()))}else{left}}){return Ok(c.get(v_next_10.get(),S("brightness"))?);}
if c.truth(B(c.eq(c.get(v_next_10.get(),S("mode"))?,S("Off")))){return Ok(D(0.0));}
if c.truth({let left=c.get(v_next_10.get(),S("mode"))?;if c.truth(left){{let left=B(c.loose(c.get(v_next_10.get(),S("brightness"))?,Null));if !c.truth(left){B(c.eq(c.get(v_next_10.get(),S("brightness"))?,D(0.0)))}else{left}}}else{left}}){return Ok(v_lastNonZeroBrightness_12.get());}
if c.truth(B(!c.loose(c.get(v_next_10.get(),S("brightness"))?,Null))){return Ok(c.get(v_next_10.get(),S("brightness"))?);}
return Err(c.new_(c.global("Error"),&[S("Corsair lighting brightness is missing.")])?);
}
Ok(U)
}
// callback @ 1133
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_29=Cell::new(U);
store(&v_id_29,arg(args,0));
Ok(B(!c.eq(v_id_29.get(),c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SIDE_KEYPAD_LED_ID")?)))
}
// callback @ 1133
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_27=Cell::new(U);
store(&v_entry_27,arg(args,0));
Ok(c.method(c.get(c.get(v_entry_27.get(),S("layer"))?,S("zones"))?,S("some"),&[c.func(v_callback_28,false,Some(this),&[])])?)
}
// callback @ 1170
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_zoneDef_34=caps[0];
let v_entry_45=Cell::new(U);
store(&v_entry_45,arg(args,0));
Ok(B(c.eq(c.get(v_entry_45.get(),S("dedicatedZoneId"))?,c.get(c.val(v_zoneDef_34),S("id"))?)))
}
// callback @ 1194
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_zoneDef_34=caps[0];
let v_entry_53=Cell::new(U);
store(&v_entry_53,arg(args,0));
Ok({let left=B(c.eq(c.get(v_entry_53.get(),S("dedicatedZoneId"))?,U));if c.truth(left){c.method(c.get(c.get(v_entry_53.get(),S("layer"))?,S("zones"))?,S("includes"),&[c.get(c.val(v_zoneDef_34),S("id"))?])?}else{left}})
}
// callback @ 1149
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_brightness_16=caps[0];
let v_sideColor_19=caps[1];
let v_fallbackSideColor_20=caps[2];
let v_layers_15=caps[3];
let v_fallbackColor_17=caps[4];
let v_fallbackSpeed_18=caps[5];
let v_primary_21=caps[6];
let v_zoneDef_34=c.slot(U);
let v_index_35=Cell::new(U);
c.assign(v_zoneDef_34,arg(args,0));
store(&v_index_35,arg(args,1));
{
let v_dedicatedEntry_36=Cell::new(U);
let v_owner_37=Cell::new(U);
let v_lit_38=Cell::new(U);
let v_sharedLayer_39=Cell::new(U);
let v_sharedMode_40=Cell::new(U);
if c.truth(B(c.eq(c.get(c.val(v_zoneDef_34),S("id"))?,c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SIDE_KEYPAD_LED_ID")?))){{
let v_lit_41=Cell::new(U);
store(&v_lit_41,{let left=B(c.cmp(c.val(v_brightness_16),D(0.0))>0.0);if c.truth(left){B(!c.eq(c.val(v_sideColor_19),Null))}else{left}});
return Ok(c.obj(&[(S("zone"),c.get(c.val(v_zoneDef_34),S("name"))?),
(S("group"),S("Zone")),
(S("hardwareZoneId"),c.add(v_index_35.get(),D(1.0))),
(S("modes"),c.list(&{let mut v_v_42=Vec::new();v_v_42.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SIDE_KEYPAD_MODES")?)?);v_v_42})),
(S("mode"),{if c.truth(v_lit_41.get()){S("Static")}else{S("Off")}}),
(S("color"),{let left=c.val(v_sideColor_19);if left.nil(){c.val(v_fallbackSideColor_20)}else{left}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("brightness"),c.val(v_brightness_16)),
(S("brightnessLevels"),c.list(&{let mut v_v_43=Vec::new();v_v_43.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_BRIGHTNESS_LEVELS")?)?);v_v_43})),
(S("writeOnly"),B(true))]));
}}
store(&v_dedicatedEntry_36,c.method(c.val(v_layers_15),S("find"),&[c.func(v_callback_44,false,Some(this),&[v_zoneDef_34])])?);
if c.truth(v_dedicatedEntry_36.get()){{
let v_dedicated_46=Cell::new(U);
let v_lit_47=Cell::new(U);
store(&v_dedicated_46,c.get(v_dedicatedEntry_36.get(),S("layer"))?);
store(&v_lit_47,{let left=B(c.cmp(c.val(v_brightness_16),D(0.0))>0.0);if c.truth(left){c.method(c.get(v_dedicated_46.get(),S("zones"))?,S("includes"),&[c.get(c.val(v_zoneDef_34),S("id"))?])?}else{left}});
return Ok(c.obj(&[(S("zone"),c.get(c.val(v_zoneDef_34),S("name"))?),
(S("group"),S("Zone")),
(S("hardwareZoneId"),c.add(v_index_35.get(),D(1.0))),
(S("modes"),c.list(&{let mut v_v_48=Vec::new();v_v_48.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"LIGHTING_MODES")?)?);v_v_48})),
(S("mode"),{if c.truth(B(!c.truth(v_lit_47.get()))){S("Off")}else{{if c.truth(B(c.eq(c.get(v_dedicated_46.get(),S("kind"))?,S("static")))){S("Static")}else{S("Spectrum")}}}}),
(S("color"),{if c.truth(B(c.eq(c.get(v_dedicated_46.get(),S("kind"))?,S("static")))){c.get(v_dedicated_46.get(),S("color"))?}else{c.val(v_fallbackColor_17)}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Spectrum")])),
(S("speeds"),c.list(&{let mut v_v_49=Vec::new();v_v_49.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_SPEEDS")?)?);v_v_49})),
(S("speed"),{if c.truth(B(c.eq(c.get(v_dedicated_46.get(),S("kind"))?,S("spectrum")))){c.get(v_dedicated_46.get(),S("speed"))?}else{c.val(v_fallbackSpeed_18)}}),
(S("brightness"),c.val(v_brightness_16)),
(S("brightnessLevels"),c.list(&{let mut v_v_50=Vec::new();v_v_50.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_BRIGHTNESS_LEVELS")?)?);v_v_50}))]));
}}
store(&v_owner_37,{let left='v_opt_51: {c.get({let optional=c.method(c.val(v_layers_15),S("find"),&[c.func(v_callback_52,false,Some(this),&[v_zoneDef_34])])?;if optional.nil(){break 'v_opt_51 U;}optional},S("layer"))?};if left.nil(){Null}else{left}});
store(&v_lit_38,{let left=B(c.cmp(c.val(v_brightness_16),D(0.0))>0.0);if c.truth(left){B(!c.eq(v_owner_37.get(),Null))}else{left}});
store(&v_sharedLayer_39,{let left=v_owner_37.get();if left.nil(){c.val(v_primary_21)}else{left}});
store(&v_sharedMode_40,{if c.truth(B(c.eq(c.get(v_sharedLayer_39.get(),S("kind"))?,S("static")))){S("Static")}else{S("Spectrum")}});
return Ok(c.obj(&[(S("zone"),c.get(c.val(v_zoneDef_34),S("name"))?),
(S("group"),S("Zone")),
(S("hardwareZoneId"),c.add(v_index_35.get(),D(1.0))),
(S("modes"),c.list(&[S("Off"),v_sharedMode_40.get()])),
(S("mode"),{if c.truth(v_lit_38.get()){v_sharedMode_40.get()}else{S("Off")}}),
(S("color"),{if c.truth(B(c.eq(c.get(v_sharedLayer_39.get(),S("kind"))?,S("static")))){c.get(v_sharedLayer_39.get(),S("color"))?}else{c.val(v_fallbackColor_17)}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("brightness"),c.val(v_brightness_16)),
(S("brightnessLevels"),c.list(&{let mut v_v_54=Vec::new();v_v_54.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_BRIGHTNESS_LEVELS")?)?);v_v_54}))]));
}
Ok(U)
}
// buildLightingZones @ 1131
fn v_buildLightingZones_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zoneDefs_14=Cell::new(U);
let v_layers_15=c.slot(U);
let v_brightness_16=c.slot(U);
let v_fallbackColor_17=c.slot(U);
let v_fallbackSpeed_18=c.slot(U);
let v_sideColor_19=c.slot(U);
let v_fallbackSideColor_20=c.slot(U);
store(&v_zoneDefs_14,arg(args,0));
c.assign(v_layers_15,arg(args,1));
c.assign(v_brightness_16,arg(args,2));
c.assign(v_fallbackColor_17,arg(args,3));
c.assign(v_fallbackSpeed_18,arg(args,4));
c.assign(v_sideColor_19,arg(args,5));
c.assign(v_fallbackSideColor_20,arg(args,6));
{
let v_primary_21=c.slot(U);
let v_anyPrimaryLit_22=Cell::new(U);
let v_anyLit_23=Cell::new(U);
let v_allZone_24=Cell::new(U);
let v_perZone_25=Cell::new(U);
c.assign(v_primary_21,c.get(c.get(c.val(v_layers_15),D(0.0))?,S("layer"))?);
store(&v_anyPrimaryLit_22,{let left=B(c.cmp(c.val(v_brightness_16),D(0.0))>0.0);if c.truth(left){c.method(c.val(v_layers_15),S("some"),&[c.func(v_callback_26,false,Some(this),&[])])?}else{left}});
store(&v_anyLit_23,{let left=v_anyPrimaryLit_22.get();if !c.truth(left){{let left=B(c.cmp(c.val(v_brightness_16),D(0.0))>0.0);if c.truth(left){B(!c.eq(c.val(v_sideColor_19),Null))}else{left}}}else{left}});
store(&v_allZone_24,c.obj(&[(S("zone"),S("All zones")),
(S("modes"),c.list(&{let mut v_v_30=Vec::new();v_v_30.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"LIGHTING_MODES")?)?);v_v_30})),
(S("mode"),{if c.truth(B(!c.truth(v_anyLit_23.get()))){S("Off")}else{{if c.truth(B(c.eq(c.get(c.val(v_primary_21),S("kind"))?,S("static")))){S("Static")}else{S("Spectrum")}}}}),
(S("color"),{if c.truth(B(c.eq(c.get(c.val(v_primary_21),S("kind"))?,S("static")))){c.get(c.val(v_primary_21),S("color"))?}else{c.val(v_fallbackColor_17)}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[S("Spectrum")])),
(S("speeds"),c.list(&{let mut v_v_31=Vec::new();v_v_31.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_SPEEDS")?)?);v_v_31})),
(S("speed"),{if c.truth(B(c.eq(c.get(c.val(v_primary_21),S("kind"))?,S("spectrum")))){c.get(c.val(v_primary_21),S("speed"))?}else{c.val(v_fallbackSpeed_18)}}),
(S("brightness"),c.val(v_brightness_16)),
(S("brightnessLevels"),c.list(&{let mut v_v_32=Vec::new();v_v_32.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_BRIGHTNESS_LEVELS")?)?);v_v_32}))]));
store(&v_perZone_25,c.method(v_zoneDefs_14.get(),S("map"),&[c.func(v_callback_33,false,Some(this),&[v_brightness_16,v_sideColor_19,v_fallbackSideColor_20,v_layers_15,v_fallbackColor_17,v_fallbackSpeed_18,v_primary_21])])?);
return Ok(c.list(&{let mut v_v_55=Vec::new();v_v_55.push(v_allZone_24.get());v_v_55.extend(c.items(v_perZone_25.get())?);v_v_55}));
}
Ok(U)
}
// callback @ 1227
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_singleZoneId_59=caps[0];
let v_id_69=Cell::new(U);
store(&v_id_69,arg(args,0));
Ok(B(!c.eq(v_id_69.get(),c.val(v_singleZoneId_59))))
}
// buildUpdatedLayer @ 1217
fn v_buildUpdatedLayer_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_existing_57=Cell::new(U);
let v_next_58=Cell::new(U);
let v_singleZoneId_59=c.slot(U);
let v_isSharedSingleZone_60=Cell::new(U);
let v_allZoneIds_61=Cell::new(U);
let v_fallbackColor_62=Cell::new(U);
let v_fallbackSpeed_63=Cell::new(U);
let v_brightnessOnlyCandidate_64=Cell::new(U);
store(&v_existing_57,arg(args,0));
store(&v_next_58,arg(args,1));
c.assign(v_singleZoneId_59,arg(args,2));
store(&v_isSharedSingleZone_60,arg(args,3));
store(&v_allZoneIds_61,arg(args,4));
store(&v_fallbackColor_62,arg(args,5));
store(&v_fallbackSpeed_63,arg(args,6));
store(&v_brightnessOnlyCandidate_64,arg(args,7));
{
let v_zones_65=Cell::new(U);
let v_color_66=Cell::new(U);
if c.truth({let left=v_brightnessOnlyCandidate_64.get();if c.truth(left){B(c.eq(c.get(v_next_58.get(),S("mode"))?,S("Off")))}else{left}}){{

return Ok(v_existing_57.get());
}}
store(&v_zones_65,{if c.truth(B(c.eq(c.val(v_singleZoneId_59),Null))){c.list(&{let mut v_v_67=Vec::new();v_v_67.extend(c.items(v_allZoneIds_61.get())?);v_v_67})}else{{if c.truth(B(c.eq(c.get(v_next_58.get(),S("mode"))?,S("Off")))){c.method(c.get(v_existing_57.get(),S("zones"))?,S("filter"),&[c.func(v_callback_68,false,Some(this),&[v_singleZoneId_59])])?}else{{if c.truth(c.method(c.get(v_existing_57.get(),S("zones"))?,S("includes"),&[c.val(v_singleZoneId_59)])?){c.list(&{let mut v_v_70=Vec::new();v_v_70.extend(c.items(c.get(v_existing_57.get(),S("zones"))?)?);v_v_70})}else{c.list(&{let mut v_v_71=Vec::new();v_v_71.extend(c.items(c.get(v_existing_57.get(),S("zones"))?)?);v_v_71.push(c.val(v_singleZoneId_59));v_v_71})}}}}}});
if c.truth(v_isSharedSingleZone_60.get()){{

return Ok({if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("static")))){{let v_obj_72=c.obj(&[]);c.copy(v_obj_72,v_existing_57.get())?;
c.set(v_obj_72,S("zones"),v_zones_65.get())?;v_obj_72}}else{{let v_obj_73=c.obj(&[]);c.copy(v_obj_73,v_existing_57.get())?;
c.set(v_obj_73,S("zones"),v_zones_65.get())?;v_obj_73}}});
}}
if c.truth(B(c.eq(c.get(v_next_58.get(),S("mode"))?,S("Off")))){{

if c.truth(B(!c.eq(c.val(v_singleZoneId_59),Null))){{

return Ok({if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("static")))){{let v_obj_74=c.obj(&[]);c.copy(v_obj_74,v_existing_57.get())?;
c.set(v_obj_74,S("zones"),v_zones_65.get())?;v_obj_74}}else{{let v_obj_75=c.obj(&[]);c.copy(v_obj_75,v_existing_57.get())?;
c.set(v_obj_75,S("zones"),v_zones_65.get())?;v_obj_75}}});
}}
return Ok(v_existing_57.get());
}}
if c.truth(v_brightnessOnlyCandidate_64.get()){{
let v_existingMode_76=Cell::new(U);
let v_zoneAlreadyPresent_77=Cell::new(U);
store(&v_existingMode_76,{if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("static")))){S("Static")}else{S("Spectrum")}});
store(&v_zoneAlreadyPresent_77,{let left=B(c.eq(c.val(v_singleZoneId_59),Null));if !c.truth(left){c.method(c.get(v_existing_57.get(),S("zones"))?,S("includes"),&[c.val(v_singleZoneId_59)])?}else{left}});
if c.truth(B(c.loose(c.get(v_next_58.get(),S("mode"))?,Null))){return Ok(v_existing_57.get());}
if c.truth({let left=B(c.eq(c.get(v_next_58.get(),S("mode"))?,v_existingMode_76.get()));if c.truth(left){v_zoneAlreadyPresent_77.get()}else{left}}){{

if c.truth({let left=B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("static")));if c.truth(left){{let left=B(c.loose(c.get(v_next_58.get(),S("color"))?,Null));if !c.truth(left){B(c.eq(c.method(c.get(v_next_58.get(),S("color"))?,S("toLowerCase"),&[])?,c.get(v_existing_57.get(),S("color"))?))}else{left}}}else{left}}){return Ok(v_existing_57.get());}
if c.truth({let left=B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("spectrum")));if c.truth(left){{let left=B(c.loose(c.get(v_next_58.get(),S("speed"))?,Null));if !c.truth(left){B(c.eq(c.get(v_next_58.get(),S("speed"))?,c.get(v_existing_57.get(),S("speed"))?))}else{left}}}else{left}}){return Ok(v_existing_57.get());}
}}
}}
if c.truth(B(c.eq(c.get(v_next_58.get(),S("mode"))?,S("Spectrum")))){{
let v_rawSpeed_78=Cell::new(U);
let v_speed_79=Cell::new(U);
let v_direction_80=Cell::new(U);
store(&v_rawSpeed_78,{let left=c.get(v_next_58.get(),S("speed"))?;if left.nil(){{if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("spectrum")))){c.get(v_existing_57.get(),S("speed"))?}else{v_fallbackSpeed_63.get()}}}else{left}});
store(&v_speed_79,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[D(3.0),c.method(c.global("Math"),S("round"),&[v_rawSpeed_78.get()])?])?])?);
store(&v_direction_80,{if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("spectrum")))){c.get(v_existing_57.get(),S("direction"))?}else{D(4.0)}});
return Ok(c.obj(&[(S("kind"),S("spectrum")),
(S("speed"),v_speed_79.get()),
(S("direction"),v_direction_80.get()),
(S("zones"),v_zones_65.get())]));
}}
store(&v_color_66,c.method({let left=c.get(v_next_58.get(),S("color"))?;if left.nil(){{if c.truth(B(c.eq(c.get(v_existing_57.get(),S("kind"))?,S("static")))){c.get(v_existing_57.get(),S("color"))?}else{v_fallbackColor_62.get()}}}else{left}},S("toLowerCase"),&[])?);
return Ok(c.obj(&[(S("kind"),S("static")),
(S("color"),v_color_66.get()),
(S("opacity"),D(100.0)),
(S("zones"),v_zones_65.get())]));
}
Ok(U)
}
// bytesEqual @ 1268
fn v_bytesEqual_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_82=Cell::new(U);
let v_b_83=Cell::new(U);
store(&v_a_82,arg(args,0));
store(&v_b_83,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_a_82.get(),S("length"))?,c.get(v_b_83.get(),S("length"))?))){return Ok(B(false));}
{let v_i_85=Cell::new(U);store(&v_i_85,D(0.0));'v_loop_84: while c.truth(B(c.cmp(v_i_85.get(),c.get(v_a_82.get(),S("length"))?)<0.0)){c.step()?;'v_loop_84_next: {if c.truth(B(!c.eq(c.get(v_a_82.get(),v_i_85.get())?,c.get(v_b_83.get(),v_i_85.get())?))){return Ok(B(false));}}let _={let old=v_i_85.get();let new=c.add(old,D(1.0));store(&v_i_85,new);new};}}
return Ok(B(true));
}
Ok(U)
}
// callback @ 1277
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_89=Cell::new(U);
store(&v_collection_89,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_89.get(),S("usagePage"))?,c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_USAGE_PAGE")?));if c.truth(left){B(c.cmp(c.get(c.get(v_collection_89.get(),S("outputReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hasCommandCollection")?,U,&[c.get(v_collection_89.get(),S("children"))?])?}else{left}})
}
// hasCommandCollection @ 1276
fn v_hasCommandCollection_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_87=Cell::new(U);
store(&v_collections_87,arg(args,0));
{

return Ok(c.method(v_collections_87.get(),S("some"),&[c.func(v_callback_88,false,Some(this),&[])])?);
}
Ok(U)
}
// hex @ 1280
fn v_hex_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_91=Cell::new(U);
let v_digits_92=Cell::new(U);
store(&v_value_91,arg(args,0));
store(&v_digits_92,arg(args,1));
{

return Ok(c.method(c.method(v_value_91.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[v_digits_92.get(),S("0")])?);
}
Ok(U)
}
// callback @ 1284
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_94=caps[0];
let v_resolve_96=Cell::new(U);
store(&v_resolve_96,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_96.get(),c.val(v_ms_94)])?)
}
// delay @ 1283
fn v_delay_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_94=c.slot(U);
c.assign(v_ms_94,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_95,false,Some(this),&[v_ms_94])])?);
}
Ok(U)
}
// callback @ 94
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_101=caps[0];
let v_dpi_102=caps[1];


Ok(c.method(this,S("writeDpiStage"),&[c.val(v_stage_101),c.val(v_dpi_102)])?)
}
// callback @ 94
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_101=c.slot(U);
let v_dpi_102=c.slot(U);
c.assign(v_stage_101,arg(args,0));
c.assign(v_dpi_102,arg(args,1));
Ok(c.method(this,S("run"),&[c.func(v_callback_103,false,Some(this),&[v_stage_101,v_dpi_102])])?)
}
// CorsairBragiHidClient_constructor @ 91
fn v_CorsairBragiHidClient_constructor_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_98=Cell::new(U);
store(&v_device_98,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_98.get())?};
if c.truth('v_opt_99: {{let recv=c.get({let optional=c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[c.get(v_device_98.get(),S("productId"))?])?;if optional.nil(){break 'v_opt_99 U;}optional},S("verifiedWrites"))?;if recv.nil(){break 'v_opt_99 U;}c.method(recv,S("includes"),&[S("dpiStageValue")])?}}){{

let _={let obj=this;let key=S("setDpiStageValue");c.set(obj,key,c.func(v_callback_100,false,Some(this),&[]))?};
}}
}
Ok(U)
}
// CorsairBragiHidClient_isSupported @ 102
fn v_CorsairBragiHidClient_isSupported_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_105=Cell::new(U);
store(&v_device_105,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_105.get(),S("vendorId"))?,c.load("m_corsair_index",super::m_corsair_index::init,"CORSAIR_VENDOR_ID")?))){return Ok(B(false));}
if c.truth({let left=B(!c.truth(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("has"),&[c.get(v_device_105.get(),S("productId"))?])?));if c.truth(left){B(!c.truth(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RECEIVERS")?,S("has"),&[c.get(v_device_105.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hasCommandCollection")?,U,&[c.get(v_device_105.get(),S("collections"))?])?);
}
Ok(U)
}
// CorsairBragiHidClient_pollIntervalMs @ 109
fn v_CorsairBragiHidClient_pollIntervalMs_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// CorsairBragiHidClient_getDpiOptions @ 110
fn v_CorsairBragiHidClient_getDpiOptions_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mouse_108=Cell::new(U);
let v_writes_109=Cell::new(U);
let v_options_110=Cell::new(U);
store(&v_mouse_108,{let left=c.get(this,S("lastMouse"))?;if left.nil(){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}});
store(&v_writes_109,c.method(this,S("writesFor"),&[v_mouse_108.get()])?);
if c.truth({let left=B(!c.truth(v_mouse_108.get()));if !c.truth(left){B(!c.truth({let left=c.method(v_writes_109.get(),S("includes"),&[S("dpi")])?;if !c.truth(left){{let left=c.method(v_writes_109.get(),S("includes"),&[S("dpiStageValue")])?;if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastStages"))?,S("length"))?,D(0.0))>0.0)}else{left}}}else{left}}))}else{left}}){return Ok(c.list(&[]));}
store(&v_options_110,c.list(&[]));
{let v_dpi_112=Cell::new(U);store(&v_dpi_112,c.get(v_mouse_108.get(),S("dpiMin"))?);'v_loop_111: while c.truth(B(c.cmp(v_dpi_112.get(),c.get(v_mouse_108.get(),S("dpiMax"))?)<=0.0)){c.step()?;'v_loop_111_next: {let _=c.method(v_options_110.get(),S("push"),&[v_dpi_112.get()])?;}let _={let old=v_dpi_112.get();let new=c.add(old,c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"DPI_OPTION_STEP")?);store(&v_dpi_112,new);new};}}
return Ok(v_options_110.get());
}
Ok(U)
}
// CorsairBragiHidClient_getSupportedPollingRates @ 120
fn v_CorsairBragiHidClient_getSupportedPollingRates_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_114=Vec::new();v_v_114.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SUPPORTED_POLLING_RATES")?)?);v_v_114}));
}
Ok(U)
}
// CorsairBragiHidClient_startNotifications @ 121
fn v_CorsairBragiHidClient_startNotifications_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_116=Cell::new(U);
store(&v__onChange_116,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// CorsairBragiHidClient_packetSize @ 123
fn v_CorsairBragiHidClient_packetSize_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_118: {c.get({let optional=c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_118 U;}optional},S("packetSize"))?};if left.nil(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{left}});
}
Ok(U)
}
// callback @ 130
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_121=Cell::new(U);
store(&v_event_121,arg(args,0));
{

let _=c.method(c.get(this,S("inbox"))?,S("push"),&[c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_121.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_121.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_121.get(),S("data"))?,S("byteLength"))?])?])?;
}
Ok(U)
}
// CorsairBragiHidClient_open @ 126
fn v_CorsairBragiHidClient_open_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("onReport"))?))){{

let _={let obj=this;let key=S("onReport");c.set(obj,key,c.func(v_callback_120,false,Some(this),&[]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
}}
}
Ok(U)
}
// CorsairBragiHidClient_close @ 136
fn v_CorsairBragiHidClient_close_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("onReport"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
}}
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onboardCache");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 147
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("readStatusDirect"),&[])?)?);
}
Ok(U)
}
// CorsairBragiHidClient_readStatus @ 146
fn v_CorsairBragiHidClient_readStatus_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_124,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 166
fn v_callback_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hwSlot_135=caps[0];
let v_entry_137=Cell::new(U);
store(&v_entry_137,arg(args,0));
Ok(B(c.eq(c.get(v_entry_137.get(),S("slot"))?,c.val(v_hwSlot_135))))
}
// callback @ 159
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiY_127=caps[0];
let v_dpi_126=caps[1];


{
let v_known_130=Cell::new(U);
let v_slot_131=Cell::new(U);
let v_mouse_132=Cell::new(U);
let v_confirmedX_133=Cell::new(U);
let v_confirmedY_134=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_known_130,{let left=c.get(this,S("lastMouse"))?;if left.nil(){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}});
if c.truth({let left={let left={let left=v_known_130.get();if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastStages"))?,S("length"))?,D(0.0))>0.0)}else{left}};if c.truth(left){B(!c.truth(c.method(c.method(this,S("writesFor"),&[v_known_130.get()])?,S("includes"),&[S("dpi")])?))}else{left}};if c.truth(left){c.method(c.method(this,S("writesFor"),&[v_known_130.get()])?,S("includes"),&[S("dpiStageValue")])?}else{left}}){{
let v_hwSlot_135=c.slot(U);
if c.truth(B(!c.eq(c.val(v_dpiY_127),c.val(v_dpi_126)))){return Err(c.new_(c.global("Error"),&[S("This Corsair mouse does not support separate X and Y DPI yet.")])?);}
c.assign(v_hwSlot_135,c.wait(c.method(this,S("value"),&[c.get(this,S("lastSlot"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?])?)?);
return Ok(c.wait(c.method(this,S("writeDpiStage"),&[c.method(c.get(this,S("lastStages"))?,S("findIndex"),&[c.func(v_callback_136,false,Some(this),&[v_hwSlot_135])])?,c.val(v_dpi_126)])?)?);
}}
let v_v_138=c.method(this,S("requireWritable"),&[S("dpi"),S("DPI")])?;store(&v_slot_131,c.get(v_v_138,S("slot"))?);store(&v_mouse_132,c.get(v_v_138,S("mouse"))?);
let _=c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"assertDpiInRange")?,U,&[c.val(v_dpi_126),v_mouse_132.get()])?;
let _=c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"assertDpiInRange")?,U,&[c.val(v_dpiY_127),v_mouse_132.get()])?;
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[v_slot_131.get()])?)?;
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setDpi"),&[v_slot_131.get(),S("x"),c.val(v_dpi_126),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?;
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setDpi"),&[v_slot_131.get(),S("y"),c.val(v_dpiY_127),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?;
store(&v_confirmedX_133,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[v_slot_131.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?])?,S("value"))?);
store(&v_confirmedY_134,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[v_slot_131.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?])?,S("value"))?);
if c.truth({let left=B(!c.eq(v_confirmedX_133.get(),c.val(v_dpi_126)));if !c.truth(left){B(!c.eq(v_confirmedY_134.get(),c.val(v_dpiY_127)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmedX_133.get(),S("toLocaleString"),&[S("en-US")])?,S("×"),c.method(v_confirmedY_134.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.val(v_dpi_126),S("toLocaleString"),&[S("en-US")])?,S("×"),c.method(c.val(v_dpiY_127),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(v_confirmedX_133.get());
}
Ok(U)
}
// CorsairBragiHidClient_setDpi @ 158
fn v_CorsairBragiHidClient_setDpi_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_126=c.slot(U);
let v_dpiY_127=c.slot(U);
c.assign(v_dpi_126,arg(args,0));
let v_v_128=arg(args,1);c.assign(v_dpiY_127,if v_v_128.undef(){c.val(v_dpi_126)}else{v_v_128});
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_129,true,Some(this),&[v_dpiY_127,v_dpi_126])])?)?);
}
Ok(U)
}
// callback @ 214
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settingsId_146=caps[0];
let v_table_151=caps[1];
let v_written_156=caps[2];


Ok(c.method(c.val(v_written_156),S("push"),&[c.list(&[c.val(v_settingsId_146),c.val(v_table_151)])])?)
}
// callback @ 215
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_headerId_145=caps[0];
let v_header_150=caps[1];
let v_written_156=caps[2];


Ok(c.method(c.val(v_written_156),S("push"),&[c.list(&[c.val(v_headerId_145),c.val(v_header_150)])])?)
}
// callback @ 220
fn v_callback_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_restored_160=caps[0];


{

let _={c.assign(v_restored_160,B(false))};
}
Ok(U)
}
// callback @ 201
fn v_callback_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_142=caps[0];
let v_headerId_145=caps[1];
let v_settingsId_146=caps[2];
let v_mouse_143=caps[3];
let v_entry_144=caps[4];
let v_dpi_141=caps[5];


{
let v_header_150=c.slot(U);
let v_table_151=c.slot(U);
let v_layout_152=Cell::new(U);
let v_ids_153=Cell::new(U);
let v_nextTable_154=Cell::new(U);
let v_nextHeader_155=Cell::new(U);
let v_written_156=c.slot(U);
c.assign(v_header_150,c.wait(c.method(this,S("readResource"),&[c.val(v_slot_142),c.val(v_headerId_145)])?)?);
c.assign(v_table_151,c.wait(c.method(this,S("readResource"),&[c.val(v_slot_142),c.val(v_settingsId_146)])?)?);
if c.truth({let left=B(!c.truth(c.val(v_header_150)));if !c.truth(left){B(!c.truth(c.val(v_table_151)))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Could not read the onboard profile, so nothing was written.")])?);}
store(&v_layout_152,{let left=c.get(c.val(v_mouse_143),S("profileLayout"))?;if left.nil(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_DEFAULT_PROFILE_LAYOUT")?}else{left}});
store(&v_ids_153,c.list(&[c.add(c.get(v_layout_152.get(),S("stageXBase"))?,D(c.num(c.get(c.val(v_entry_144),S("slot"))?)*c.num(c.get(v_layout_152.get(),S("stageStride"))?)))]));
if c.truth(B(!c.eq(c.get(v_layout_152.get(),S("stageYBase"))?,Null))){let _=c.method(v_ids_153.get(),S("push"),&[c.add(c.get(v_layout_152.get(),S("stageYBase"))?,D(c.num(c.get(c.val(v_entry_144),S("slot"))?)*c.num(c.get(v_layout_152.get(),S("stageStride"))?)))])?;}
store(&v_nextTable_154,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("profileSettingValues"),&[c.val(v_table_151),v_ids_153.get(),c.val(v_dpi_141)])?);
store(&v_nextHeader_155,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("nextProfileRevision"),&[c.val(v_header_150)])?);
c.assign(v_written_156,c.list(&[]));
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("storeResource"),&[c.val(v_slot_142),c.val(v_settingsId_146),v_nextTable_154.get(),c.func(v_callback_157,false,Some(this),&[v_settingsId_146,v_table_151,v_written_156])])?)?;
let _=c.wait(c.method(this,S("storeResource"),&[c.val(v_slot_142),c.val(v_headerId_145),v_nextHeader_155.get(),c.func(v_callback_158,false,Some(this),&[v_headerId_145,v_header_150,v_written_156])])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_159=Cell::new(U);store(&v_error_159,caught);{
let v_restored_160=c.slot(U);
c.assign(v_restored_160,B(true));
{'v_loop_161: for elem in c.items(c.val(v_written_156))?{c.step()?;let v_id_162=Cell::new(U);
let v_previous_163=Cell::new(U);let v_v_164=elem;store(&v_id_162,c.get(v_v_164,D(0.0))?);store(&v_previous_163,c.get(v_v_164,D(1.0))?);'v_loop_161_next: {let _=c.wait(c.method(c.method(this,S("storeResource"),&[c.val(v_slot_142),v_id_162.get(),v_previous_163.get()])?,S("catch"),&[c.func(v_callback_165,false,Some(this),&[v_restored_160])])?)?;}}}
if c.truth(c.val(v_restored_160)){return Err(v_error_159.get());}
return Err(c.new_(c.global("Error"),&[S("The DPI save failed and the previous profile could not be put back, so the mouse may hold a half-saved profile. Check its DPI stages."),c.obj(&[(S("cause"),v_error_159.get())])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 227
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_140=caps[0];
let v_dpi_141=caps[1];
let v_item_167=Cell::new(U);
let v_index_168=Cell::new(U);
store(&v_item_167,arg(args,0));
store(&v_index_168,arg(args,1));
Ok({if c.truth(B(c.eq(v_index_168.get(),c.val(v_stage_140)))){{let v_obj_169=c.obj(&[]);c.copy(v_obj_169,v_item_167.get())?;
c.set(v_obj_169,S("x"),c.val(v_dpi_141))?;
c.set(v_obj_169,S("y"),c.val(v_dpi_141))?;v_obj_169}}else{v_item_167.get()}})
}
// CorsairBragiHidClient_writeDpiStage @ 187
fn v_CorsairBragiHidClient_writeDpiStage_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_140=c.slot(U);
let v_dpi_141=c.slot(U);
c.assign(v_stage_140,arg(args,0));
c.assign(v_dpi_141,arg(args,1));
{
let v_slot_142=c.slot(U);
let v_mouse_143=c.slot(U);
let v_entry_144=c.slot(U);
let v_headerId_145=c.slot(U);
let v_settingsId_146=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_147=c.method(this,S("requireWritable"),&[S("dpiStageValue"),S("DPI stage values")])?;c.assign(v_slot_142,c.get(v_v_147,S("slot"))?);c.assign(v_mouse_143,c.get(v_v_147,S("mouse"))?);
let _=c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"assertDpiInRange")?,U,&[c.val(v_dpi_141),c.val(v_mouse_143)])?;
c.assign(v_entry_144,c.get(c.get(this,S("lastStages"))?,c.val(v_stage_140))?);
c.assign(v_headerId_145,c.get(c.val(v_mouse_143),S("profileHeaderId"))?);
c.assign(v_settingsId_146,c.get(this,S("lastSettingsResourceId"))?);
if c.truth({let left={let left=B(!c.truth(c.val(v_entry_144)));if !c.truth(left){B(c.eq(c.val(v_headerId_145),U))}else{left}};if !c.truth(left){B(c.eq(c.val(v_settingsId_146),Null))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse's DPI stage "),c.add(c.val(v_stage_140),D(1.0)),S(" has not been read, so it cannot be changed.")])])?);
}}
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[c.val(v_slot_142)])?)?;
let _={let obj=this;let key=S("resourceHandle");c.set(obj,key,{let left='v_opt_148: {c.get({let optional=c.get(c.val(v_mouse_143),S("resourceAccess"))?;if optional.nil(){break 'v_opt_148 U;}optional},S("handle"))?};if left.nil(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_GENERIC_HANDLE")?}else{left}})?};
let _={let obj=this;let key=S("onboardCache");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("withSoftwareMode"),&[c.val(v_slot_142),c.func(v_callback_149,true,Some(this),&[v_slot_142,v_headerId_145,v_settingsId_146,v_mouse_143,v_entry_144,v_dpi_141])])?)?;
let _=c.method(this,S("assertReturnedToHardwareMode"),&[c.val(v_slot_142)])?;
let _={let obj=this;let key=S("lastStages");c.set(obj,key,c.method(c.get(this,S("lastStages"))?,S("map"),&[c.func(v_callback_166,false,Some(this),&[v_stage_140,v_dpi_141])])?)?};
if c.truth(B(c.eq(c.wait(c.method(this,S("value"),&[c.val(v_slot_142),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?])?)?,c.get(c.val(v_entry_144),S("slot"))?))){{
let v_liveX_170=Cell::new(U);
let v_liveY_171=Cell::new(U);
store(&v_liveX_170,c.wait(c.method(this,S("value"),&[c.val(v_slot_142),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?);
store(&v_liveY_171,c.wait(c.method(this,S("value"),&[c.val(v_slot_142),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?);
if c.truth({let left=B(!c.eq(v_liveX_170.get(),c.val(v_dpi_141)));if !c.truth(left){B(!c.eq(v_liveY_171.get(),c.val(v_dpi_141)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The DPI was saved to the stage, but the mouse is not using it yet. Switch stages or reconnect the mouse.")])?);
}}
}}
return Ok(c.val(v_dpi_141));
}
Ok(U)
}
// callback @ 261
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_175=caps[0];
let v_byte_184=Cell::new(U);
let v_index_185=Cell::new(U);
store(&v_byte_184,arg(args,0));
store(&v_index_185,arg(args,1));
Ok(B(!c.eq(v_byte_184.get(),c.get(c.val(v_data_175),v_index_185.get())?)))
}
// CorsairBragiHidClient_storeResource @ 244
fn v_CorsairBragiHidClient_storeResource_172(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_173=Cell::new(U);
let v_resourceId_174=Cell::new(U);
let v_data_175=c.slot(U);
let v_onWrite_176=Cell::new(U);
store(&v_slot_173,arg(args,0));
store(&v_resourceId_174,arg(args,1));
c.assign(v_data_175,arg(args,2));
store(&v_onWrite_176,arg(args,3));
{
let v_handle_177=Cell::new(U);
let v_stored_178=Cell::new(U);
store(&v_handle_177,c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_GENERIC_HANDLE")?);
let _=c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("openHandle"),&[v_slot_173.get(),v_handle_177.get(),v_resourceId_174.get(),c.get(this,S("packetSize"))?])?,v_resourceId_174.get(),S("answer")])?)?;
{let result=(||->Result<Flow,V>{{
let v_probe_179=Cell::new(U);
store(&v_probe_179,c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("probeHandle"),&[v_slot_173.get(),v_handle_177.get(),c.get(this,S("packetSize"))?])?,v_resourceId_174.get(),S("answer")])?)?);
if c.truth(B(!c.eq(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("handleSize"),&[v_probe_179.get()])?,c.get(c.val(v_data_175),S("length"))?))){{

return Err(c.new_(c.global("Error"),&[S("The onboard profile changed size, so it was not written.")])?);
}}
let _='v_opt_180: {c.call({let optional=v_onWrite_176.get();if optional.nil(){break 'v_opt_180 U;}optional},U,&[])?};
{'v_loop_181: for elem in c.items(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("writeHandle"),&[v_slot_173.get(),v_handle_177.get(),c.val(v_data_175),c.get(this,S("packetSize"))?])?)?{c.step()?;let v_packet_182=Cell::new(U);store(&v_packet_182,elem);'v_loop_181_next: {{

let _=c.wait(c.method(this,S("exchange"),&[v_packet_182.get(),v_resourceId_174.get(),S("acknowledge")])?)?;
}}}}
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("closeResource"),&[v_slot_173.get(),v_handle_177.get(),v_resourceId_174.get()])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_stored_178,c.wait(c.method(this,S("readResource"),&[v_slot_173.get(),v_resourceId_174.get()])?)?);
if c.truth({let left={let left=B(!c.truth(v_stored_178.get()));if !c.truth(left){B(!c.eq(c.get(v_stored_178.get(),S("length"))?,c.get(c.val(v_data_175),S("length"))?))}else{left}};if !c.truth(left){c.method(v_stored_178.get(),S("some"),&[c.func(v_callback_183,false,Some(this),&[v_data_175])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the onboard profile change.")])?);
}}
}
Ok(U)
}
// callback @ 267
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_187=caps[0];


{
let v_slot_189=Cell::new(U);
let v_raw_190=Cell::new(U);
let v_confirmed_191=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_192=c.method(this,S("requireWritable"),&[S("angleSnapping"),S("angle snapping")])?;store(&v_slot_189,c.get(v_v_192,S("slot"))?);
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[v_slot_189.get()])?)?;
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setAngleSnapping"),&[v_slot_189.get(),c.val(v_enabled_187),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("angleSnapping"))?])?)?;
store(&v_raw_190,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[v_slot_189.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("angleSnapping"))?])?)?])?,S("value"))?);
store(&v_confirmed_191,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("angleSnapping"),&[v_raw_190.get()])?);
if c.truth(B(!c.eq(v_confirmed_191.get(),c.val(v_enabled_187)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept angle snapping "),{if c.truth(B(c.eq(v_confirmed_191.get(),Null))){c.concat(&[S("unknown ("),v_raw_190.get(),S(")")])}else{{if c.truth(v_confirmed_191.get()){S("on")}else{S("off")}}}},S(".")])])?);
}}
return Ok(v_confirmed_191.get());
}
Ok(U)
}
// CorsairBragiHidClient_setAngleSnapping @ 266
fn v_CorsairBragiHidClient_setAngleSnapping_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_187=c.slot(U);
c.assign(v_enabled_187,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_188,true,Some(this),&[v_enabled_187])])?)?);
}
Ok(U)
}
// callback @ 282
fn v_callback_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_194=caps[0];


{
let v_slot_196=Cell::new(U);
let v_raw_197=Cell::new(U);
let v_confirmed_198=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_199=c.method(this,S("requireWritable"),&[S("liftOffDistance"),S("lift-off distance")])?;store(&v_slot_196,c.get(v_v_199,S("slot"))?);
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[v_slot_196.get()])?)?;
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setLiftOffDistance"),&[v_slot_196.get(),c.val(v_value_194),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("liftOffDistance"))?])?)?;
store(&v_raw_197,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[v_slot_196.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("liftOffDistance"))?])?)?])?,S("value"))?);
store(&v_confirmed_198,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("liftOffDistance"),&[v_raw_197.get()])?);
if c.truth(B(!c.eq(v_confirmed_198.get(),c.val(v_value_194)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lift-off distance "),{let left=v_confirmed_198.get();if left.nil(){c.concat(&[S("unknown ("),v_raw_197.get(),S(")")])}else{left}},S(" instead of "),c.val(v_value_194),S(".")])])?);
}}
return Ok(v_confirmed_198.get());
}
Ok(U)
}
// CorsairBragiHidClient_setLiftOffDistance @ 281
fn v_CorsairBragiHidClient_setLiftOffDistance_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_194=c.slot(U);
c.assign(v_value_194,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_195,true,Some(this),&[v_value_194])])?)?);
}
Ok(U)
}
// callback @ 310
fn v_callback_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_203=caps[0];
let v_hwSlot_206=caps[1];


Ok(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setDpiStage"),&[c.val(v_slot_203),c.val(v_hwSlot_206),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?])?)
}
// callback @ 324
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmedSlot_208=caps[0];
let v_s_215=Cell::new(U);
store(&v_s_215,arg(args,0));
Ok(B(c.eq(c.get(v_s_215.get(),S("slot"))?,c.val(v_confirmedSlot_208))))
}
// callback @ 300
fn v_callback_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_201=caps[0];


{
let v_slot_203=c.slot(U);
let v_mouse_204=Cell::new(U);
let v_entry_205=Cell::new(U);
let v_hwSlot_206=c.slot(U);
let v_maxStages_207=Cell::new(U);
let v_confirmedSlot_208=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_209=c.method(this,S("requireWritable"),&[S("dpiStage"),S("DPI stage")])?;c.assign(v_slot_203,c.get(v_v_209,S("slot"))?);store(&v_mouse_204,c.get(v_v_209,S("mouse"))?);
store(&v_entry_205,c.get(c.get(this,S("lastStages"))?,c.val(v_stage_201))?);
c.assign(v_hwSlot_206,{if c.truth(v_entry_205.get()){c.get(v_entry_205.get(),S("slot"))?}else{c.val(v_stage_201)}});
store(&v_maxStages_207,{if c.truth(B(c.cmp(c.get(c.get(this,S("lastStages"))?,S("length"))?,D(0.0))>0.0)){c.get(c.get(this,S("lastStages"))?,S("length"))?}else{D(5.0)}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_201)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_201),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_201),v_maxStages_207.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not have a DPI stage "),c.add(c.val(v_stage_201),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[c.val(v_slot_203)])?)?;
let _=c.wait(c.method(this,S("sendWrite"),&[c.val(v_slot_203),v_mouse_204.get(),c.func(v_callback_210,false,Some(this),&[v_slot_203,v_hwSlot_206])])?)?;
c.assign(v_confirmedSlot_208,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[c.val(v_slot_203),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?])?)?])?,S("value"))?);
if c.truth(B(!c.eq(c.val(v_confirmedSlot_208),c.val(v_hwSlot_206)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI stage "),c.add(c.val(v_confirmedSlot_208),D(1.0)),S(" instead of "),c.add(c.val(v_hwSlot_206),D(1.0)),S(".")])])?);
}}
if c.truth({let left=v_entry_205.get();if c.truth(left){'v_opt_211: {{let recv=c.get(v_mouse_204.get(),S("verifiedWrites"))?;if recv.nil(){break 'v_opt_211 U;}c.method(recv,S("includes"),&[S("dpi")])?}}}else{left}}){{
let v_confirmedX_212=Cell::new(U);
let v_confirmedY_213=Cell::new(U);
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setDpi"),&[c.val(v_slot_203),S("x"),c.get(v_entry_205.get(),S("x"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?;
let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setDpi"),&[c.val(v_slot_203),S("y"),c.get(v_entry_205.get(),S("y"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?;
store(&v_confirmedX_212,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[c.val(v_slot_203),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?])?,S("value"))?);
store(&v_confirmedY_213,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[c.val(v_slot_203),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?])?,S("value"))?);
if c.truth({let left=B(!c.eq(v_confirmedX_212.get(),c.get(v_entry_205.get(),S("x"))?));if !c.truth(left){B(!c.eq(v_confirmedY_213.get(),c.get(v_entry_205.get(),S("y"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmedX_212.get(),S("toLocaleString"),&[S("en-US")])?,S("×"),c.method(v_confirmedY_213.get(),S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.get(v_entry_205.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S("×"),c.method(c.get(v_entry_205.get(),S("y"))?,S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}}
return Ok({if c.truth(B(c.cmp(c.get(c.get(this,S("lastStages"))?,S("length"))?,D(0.0))>0.0)){c.method(c.get(this,S("lastStages"))?,S("findIndex"),&[c.func(v_callback_214,false,Some(this),&[v_confirmedSlot_208])])?}else{c.val(v_confirmedSlot_208)}});
}
Ok(U)
}
// CorsairBragiHidClient_setActiveDpiStage @ 299
fn v_CorsairBragiHidClient_setActiveDpiStage_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_201=c.slot(U);
c.assign(v_stage_201,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_202,true,Some(this),&[v_stage_201])])?)?);
}
Ok(U)
}
// callback @ 406
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_zone_249=Cell::new(U);
store(&v_zone_249,arg(args,0));
Ok(c.get(v_zone_249.get(),S("id"))?)
}
// callback @ 408
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_singleZoneDef_224=caps[0];
let v_entry_251=Cell::new(U);
store(&v_entry_251,arg(args,0));
Ok(B(c.eq(c.get(v_entry_251.get(),S("dedicatedZoneId"))?,c.get(c.val(v_singleZoneDef_224),S("id"))?)))
}
// callback @ 414
fn v_callback_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_singleZoneDef_224=caps[0];
let v_entry_253=Cell::new(U);
store(&v_entry_253,arg(args,0));
Ok({let left=B(c.eq(c.get(v_entry_253.get(),S("dedicatedZoneId"))?,U));if c.truth(left){c.method(c.get(c.get(v_entry_253.get(),S("layer"))?,S("zones"))?,S("includes"),&[c.get(c.val(v_singleZoneDef_224),S("id"))?])?}else{left}})
}
// callback @ 415
fn v_callback_254(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_255=Cell::new(U);
store(&v_entry_255,arg(args,0));
Ok(B(c.eq(c.get(v_entry_255.get(),S("dedicatedZoneId"))?,U)))
}
// callback @ 419
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_singleZoneDef_224=caps[0];
let v_allZoneIds_226=caps[1];
let v_next_217=caps[2];
let v_isSharedSingleZone_228=caps[3];
let v_explicitBrightnessChange_225=caps[4];
let v_entry_257=Cell::new(U);
store(&v_entry_257,arg(args,0));
{
let v_entryAllZones_258=Cell::new(U);
let v_nextLayer_259=Cell::new(U);
let v_previousBytes_260=Cell::new(U);
let v_nextBytes_261=Cell::new(U);
store(&v_entryAllZones_258,{if c.truth({let left=B(c.eq(c.val(v_singleZoneDef_224),U));if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastLightingLayers"))?,S("length"))?,D(1.0))>0.0)}else{left}}){{if c.truth(B(!c.eq(c.get(v_entry_257.get(),S("dedicatedZoneId"))?,U))){c.list(&[c.get(v_entry_257.get(),S("dedicatedZoneId"))?])}else{{if c.truth(B(c.cmp(c.get(c.get(c.get(v_entry_257.get(),S("layer"))?,S("zones"))?,S("length"))?,D(0.0))>0.0)){c.get(c.get(v_entry_257.get(),S("layer"))?,S("zones"))?}else{c.val(v_allZoneIds_226)}}}}}else{c.val(v_allZoneIds_226)}});
store(&v_nextLayer_259,c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"buildUpdatedLayer")?,U,&[c.get(v_entry_257.get(),S("layer"))?,c.val(v_next_217),{if c.truth(c.val(v_singleZoneDef_224)){c.get(c.val(v_singleZoneDef_224),S("id"))?}else{Null}},c.val(v_isSharedSingleZone_228),v_entryAllZones_258.get(),c.get(this,S("lastStaticColor"))?,c.get(this,S("lastSpectrumSpeed"))?,c.val(v_explicitBrightnessChange_225)])?);
store(&v_previousBytes_260,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("lightingLayer"),&[c.get(v_entry_257.get(),S("layer"))?])?);
store(&v_nextBytes_261,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("lightingLayer"),&[v_nextLayer_259.get()])?);
return Ok(c.obj(&[(S("entry"),v_entry_257.get()),
(S("nextLayer"),v_nextLayer_259.get()),
(S("nextBytes"),v_nextBytes_261.get()),
(S("changed"),B(!c.truth(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"bytesEqual")?,U,&[v_previousBytes_260.get(),v_nextBytes_261.get()])?)))]));
}
Ok(U)
}
// callback @ 432
fn v_callback_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_u_263=Cell::new(U);
store(&v_u_263,arg(args,0));
Ok(c.get(v_u_263.get(),S("changed"))?)
}
// callback @ 335
fn v_callback_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_217=caps[0];


{
let v_slot_219=Cell::new(U);
let v_mouse_220=Cell::new(U);
let v_canWriteLayers_221=Cell::new(U);
let v_zoneDefs_222=Cell::new(U);
let v_isSingleZone_223=Cell::new(U);
let v_singleZoneDef_224=c.slot(U);
let v_explicitBrightnessChange_225=c.slot(U);
let v_allZoneIds_226=c.slot(U);
let v_dedicatedEntry_227=Cell::new(U);
let v_isSharedSingleZone_228=c.slot(U);
let v_targetEntries_229=Cell::new(U);
let v_updates_230=Cell::new(U);
let v_layerChanged_231=Cell::new(U);
let v_primaryNext_232=Cell::new(U);
let v_syncSideColor_233=Cell::new(U);
let v_sideChanged_234=Cell::new(U);
let v_backup_235=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_236=c.method(this,S("requireWritable"),&[S("brightness"),S("lighting brightness")])?;store(&v_slot_219,c.get(v_v_236,S("slot"))?);store(&v_mouse_220,c.get(v_v_236,S("mouse"))?);
store(&v_canWriteLayers_221,c.call(c.global("Boolean"),U,&[{let left={let left='v_opt_237: {{let recv=c.get(v_mouse_220.get(),S("verifiedWrites"))?;if recv.nil(){break 'v_opt_237 U;}c.method(recv,S("includes"),&[S("lighting")])?}};if c.truth(left){'v_opt_238: {c.get({let optional=c.get(v_mouse_220.get(),S("lightingZones"))?;if optional.nil(){break 'v_opt_238 U;}optional},S("length"))?}}else{left}};if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastLightingLayers"))?,S("length"))?,D(0.0))>0.0)}else{left}}])?);
if c.truth(B(!c.truth(v_canWriteLayers_221.get()))){{
let v_target_239=Cell::new(U);
if c.truth(B(!c.loose(c.get(c.val(v_next_217),S("hardwareZoneId"))?,Null))){{

return Err(c.new_(c.global("Error"),&[S("Onboard lighting layers are unavailable for per-zone Corsair lighting updates.")])?);
}}
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[v_slot_219.get()])?)?;
store(&v_target_239,c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"resolveBrightnessTarget")?,U,&[c.val(v_next_217),c.get(this,S("lastBrightness"))?,c.get(this,S("lastNonZeroBrightness"))?])?);
let _=c.wait(c.method(this,S("writeBrightness"),&[v_slot_219.get(),v_mouse_220.get(),v_target_239.get()])?)?;
return Ok(U);
}}
store(&v_zoneDefs_222,c.get(v_mouse_220.get(),S("lightingZones"))?);
store(&v_isSingleZone_223,B(!c.loose(c.get(c.val(v_next_217),S("hardwareZoneId"))?,Null)));
c.assign(v_singleZoneDef_224,{if c.truth(v_isSingleZone_223.get()){c.get(v_zoneDefs_222.get(),D(c.num(c.get(c.val(v_next_217),S("hardwareZoneId"))?)-c.num(D(1.0))))?}else{U}});
if c.truth({let left=v_isSingleZone_223.get();if c.truth(left){B(!c.truth(c.val(v_singleZoneDef_224)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown Corsair lighting zone "),c.get(c.val(v_next_217),S("hardwareZoneId"))?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("ensureHardwareMode"),&[v_slot_219.get()])?)?;
c.assign(v_explicitBrightnessChange_225,{let left=B(!c.loose(c.get(c.val(v_next_217),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_next_217),S("brightness"))?,c.get(this,S("lastBrightness"))?))}else{left}});
if c.truth(c.val(v_explicitBrightnessChange_225)){{

let _=c.wait(c.method(this,S("writeBrightness"),&[v_slot_219.get(),v_mouse_220.get(),c.get(c.val(v_next_217),S("brightness"))?])?)?;
}}else{if c.truth({let left=B(!c.truth(v_isSingleZone_223.get()));if c.truth(left){B(c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Off")))}else{left}}){{

let _=c.wait(c.method(this,S("writeBrightness"),&[v_slot_219.get(),v_mouse_220.get(),D(0.0)])?)?;
return Ok(U);
}}else{if c.truth({let left={let left=c.get(c.val(v_next_217),S("mode"))?;if c.truth(left){B(!c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Off")))}else{left}};if c.truth(left){B(c.eq(c.get(this,S("lastBrightness"))?,D(0.0)))}else{left}}){{

let _=c.wait(c.method(this,S("writeBrightness"),&[v_slot_219.get(),v_mouse_220.get(),c.get(this,S("lastNonZeroBrightness"))?])?)?;
}}}}
if c.truth(B(c.eq('v_opt_240: {c.get({let optional=c.val(v_singleZoneDef_224);if optional.nil(){break 'v_opt_240 U;}optional},S("id"))?},c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SIDE_KEYPAD_LED_ID")?))){{
let v_nextSideColor_241=Cell::new(U);
let v_backup_242=Cell::new(U);
if c.truth({let left=c.val(v_explicitBrightnessChange_225);if c.truth(left){B(c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Off")))}else{left}}){return Ok(U);}
store(&v_nextSideColor_241,{if c.truth(B(c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Off")))){Null}else{c.method({let left={let left=c.get(c.val(v_next_217),S("color"))?;if left.nil(){c.get(this,S("lastSideColor"))?}else{left}};if left.nil(){c.get(this,S("lastNonZeroSideColor"))?}else{left}},S("toLowerCase"),&[])?}});
if c.truth({let left=c.val(v_explicitBrightnessChange_225);if c.truth(left){B(c.eq(v_nextSideColor_241.get(),c.get(this,S("lastSideColor"))?))}else{left}}){return Ok(U);}
let v_v_243=c.wait(c.method(this,S("stripProfileIndicatorOverride"),&[v_slot_219.get(),B(true)])?)?;store(&v_backup_242,c.get(v_v_243,S("backup"))?);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("reloadHardwareMode"),&[v_slot_219.get(),v_nextSideColor_241.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_244=Cell::new(U);store(&v_error_244,caught);{

let _=c.wait(c.method(this,S("restoreProfileSettingsBackup"),&[v_slot_219.get(),v_backup_242.get()])?)?;
return Err(v_error_244.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("lastSideColor");c.set(obj,key,v_nextSideColor_241.get())?};
if c.truth({let left=v_nextSideColor_241.get();if c.truth(left){B(!c.eq(v_nextSideColor_241.get(),S("#000000")))}else{left}}){let _={let obj=this;let key=S("lastNonZeroSideColor");c.set(obj,key,v_nextSideColor_241.get())?};}
return Ok(U);
}}
if c.truth({let left={let left=B(!c.truth(v_isSingleZone_223.get()));if c.truth(left){c.val(v_explicitBrightnessChange_225)}else{left}};if c.truth(left){B(!c.truth(c.get(this,S("pendingLightingReload"))?))}else{left}}){{
let v_primary_245=Cell::new(U);
let v_primaryMode_246=Cell::new(U);
let v_sameAsDisplayedAllZones_247=Cell::new(U);
store(&v_primary_245,c.get(c.get(c.get(this,S("lastLightingLayers"))?,D(0.0))?,S("layer"))?);
store(&v_primaryMode_246,{if c.truth(B(c.eq(c.get(v_primary_245.get(),S("kind"))?,S("static")))){S("Static")}else{S("Spectrum")}});
store(&v_sameAsDisplayedAllZones_247,{let left={let left=B(c.loose(c.get(c.val(v_next_217),S("mode"))?,Null));if !c.truth(left){B(c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Off")))}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(c.val(v_next_217),S("mode"))?,v_primaryMode_246.get()));if c.truth(left){{let left={let left=B(c.eq(c.get(v_primary_245.get(),S("kind"))?,S("static")));if c.truth(left){{let left=B(c.loose(c.get(c.val(v_next_217),S("color"))?,Null));if !c.truth(left){B(c.eq(c.method(c.get(c.val(v_next_217),S("color"))?,S("toLowerCase"),&[])?,c.get(v_primary_245.get(),S("color"))?))}else{left}}}else{left}};if !c.truth(left){{let left=B(c.eq(c.get(v_primary_245.get(),S("kind"))?,S("spectrum")));if c.truth(left){{let left=B(c.loose(c.get(c.val(v_next_217),S("speed"))?,Null));if !c.truth(left){B(c.eq(c.get(c.val(v_next_217),S("speed"))?,c.get(v_primary_245.get(),S("speed"))?))}else{left}}}else{left}}}else{left}}}else{left}}}else{left}});
if c.truth(v_sameAsDisplayedAllZones_247.get()){return Ok(U);}
}}
c.assign(v_allZoneIds_226,c.method(v_zoneDefs_222.get(),S("map"),&[c.func(v_callback_248,false,Some(this),&[])])?);
store(&v_dedicatedEntry_227,{if c.truth(c.val(v_singleZoneDef_224)){c.method(c.get(this,S("lastLightingLayers"))?,S("find"),&[c.func(v_callback_250,false,Some(this),&[v_singleZoneDef_224])])?}else{U}});
c.assign(v_isSharedSingleZone_228,{let left=B(!c.eq(c.val(v_singleZoneDef_224),U));if c.truth(left){B(c.eq(v_dedicatedEntry_227.get(),U))}else{left}});
store(&v_targetEntries_229,{if c.truth(c.val(v_singleZoneDef_224)){c.list(&[{let left={let left={let left=v_dedicatedEntry_227.get();if left.nil(){c.method(c.get(this,S("lastLightingLayers"))?,S("find"),&[c.func(v_callback_252,false,Some(this),&[v_singleZoneDef_224])])?}else{left}};if left.nil(){c.method(c.get(this,S("lastLightingLayers"))?,S("find"),&[c.func(v_callback_254,false,Some(this),&[])])?}else{left}};if left.nil(){c.get(c.get(this,S("lastLightingLayers"))?,D(0.0))?}else{left}}])}else{c.get(this,S("lastLightingLayers"))?}});
store(&v_updates_230,c.method(v_targetEntries_229.get(),S("map"),&[c.func(v_callback_256,false,Some(this),&[v_singleZoneDef_224,v_allZoneIds_226,v_next_217,v_isSharedSingleZone_228,v_explicitBrightnessChange_225])])?);
store(&v_layerChanged_231,c.method(v_updates_230.get(),S("some"),&[c.func(v_callback_262,false,Some(this),&[])])?);
if c.truth({let left={let left=c.val(v_explicitBrightnessChange_225);if c.truth(left){B(!c.truth(v_layerChanged_231.get()))}else{left}};if c.truth(left){B(!c.truth(c.get(this,S("pendingLightingReload"))?))}else{left}}){{

return Ok(U);
}}
store(&v_primaryNext_232,c.get(c.get(v_updates_230.get(),D(0.0))?,S("nextLayer"))?);
store(&v_syncSideColor_233,{if c.truth({let left={let left=B(!c.truth(v_isSingleZone_223.get()));if c.truth(left){B(c.eq(c.get(v_primaryNext_232.get(),S("kind"))?,S("static")))}else{left}};if c.truth(left){B(c.eq(c.get(c.val(v_next_217),S("mode"))?,S("Static")))}else{left}}){c.get(v_primaryNext_232.get(),S("color"))?}else{{let left=c.get(this,S("lastSideColor"))?;if left.nil(){U}else{left}}}});
store(&v_sideChanged_234,{let left=B(!c.eq(v_syncSideColor_233.get(),U));if c.truth(left){B(!c.eq(v_syncSideColor_233.get(),c.get(this,S("lastSideColor"))?))}else{left}});
if c.truth({let left={let left=B(!c.truth(v_layerChanged_231.get()));if c.truth(left){B(!c.truth(v_sideChanged_234.get()))}else{left}};if c.truth(left){B(!c.truth(c.get(this,S("pendingLightingReload"))?))}else{left}}){return Ok(U);}
let v_v_264={if c.truth(B(!c.eq(v_syncSideColor_233.get(),U))){c.wait(c.method(this,S("stripProfileIndicatorOverride"),&[v_slot_219.get(),B(false)])?)?}else{c.obj(&[(S("backup"),Null)])}};store(&v_backup_235,c.get(v_v_264,S("backup"))?);
if c.truth(v_layerChanged_231.get()){{

{let result=match (||->Result<Flow,V>{{

{'v_loop_265: for elem in c.items(v_updates_230.get())?{c.step()?;let v_entry_266=Cell::new(U);
let v_nextLayer_267=Cell::new(U);
let v_nextBytes_268=Cell::new(U);
let v_changed_269=Cell::new(U);let v_v_270=elem;store(&v_entry_266,c.get(v_v_270,S("entry"))?);store(&v_nextLayer_267,c.get(v_v_270,S("nextLayer"))?);store(&v_nextBytes_268,c.get(v_v_270,S("nextBytes"))?);store(&v_changed_269,c.get(v_v_270,S("changed"))?);'v_loop_265_next: {{
let v_confirmed_271=Cell::new(U);
if c.truth(B(!c.truth(v_changed_269.get()))){break 'v_loop_265_next;}
let _=c.wait(c.method(this,S("writeResource"),&[v_slot_219.get(),c.get(v_entry_266.get(),S("resourceId"))?,v_nextBytes_268.get()])?)?;
store(&v_confirmed_271,c.wait(c.method(this,S("readResource"),&[v_slot_219.get(),c.get(v_entry_266.get(),S("resourceId"))?])?)?);
if c.truth({let left=B(!c.truth(v_confirmed_271.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"bytesEqual")?,U,&[v_confirmed_271.get(),v_nextBytes_268.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not retain the lighting change on resource 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[c.get(v_entry_266.get(),S("resourceId"))?,D(4.0)])?,S(".")])])?);
}}
let _={let obj=v_entry_266.get();let key=S("layer");c.set(obj,key,v_nextLayer_267.get())?};
if c.truth(B(c.eq(c.get(v_nextLayer_267.get(),S("kind"))?,S("static")))){let _={let obj=this;let key=S("lastStaticColor");c.set(obj,key,c.get(v_nextLayer_267.get(),S("color"))?)?};}
if c.truth(B(c.eq(c.get(v_nextLayer_267.get(),S("kind"))?,S("spectrum")))){let _={let obj=this;let key=S("lastSpectrumSpeed");c.set(obj,key,c.get(v_nextLayer_267.get(),S("speed"))?)?};}
let _={let obj=this;let key=S("pendingLightingReload");c.set(obj,key,B(true))?};
}}}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_272=Cell::new(U);store(&v_error_272,caught);{

let _=c.wait(c.method(this,S("restoreProfileSettingsBackup"),&[v_slot_219.get(),v_backup_235.get()])?)?;
return Err(v_error_272.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("reloadHardwareMode"),&[v_slot_219.get(),v_syncSideColor_233.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_273=Cell::new(U);store(&v_error_273,caught);{

if c.truth(B(!c.truth(v_layerChanged_231.get()))){let _=c.wait(c.method(this,S("restoreProfileSettingsBackup"),&[v_slot_219.get(),v_backup_235.get()])?)?;}
return Err(v_error_273.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let obj=this;let key=S("pendingLightingReload");c.set(obj,key,B(false))?};
if c.truth(B(!c.eq(v_syncSideColor_233.get(),U))){{

let _={let obj=this;let key=S("lastSideColor");c.set(obj,key,v_syncSideColor_233.get())?};
if c.truth({let left=v_syncSideColor_233.get();if c.truth(left){B(!c.eq(v_syncSideColor_233.get(),S("#000000")))}else{left}}){let _={let obj=this;let key=S("lastNonZeroSideColor");c.set(obj,key,v_syncSideColor_233.get())?};}
}}
}
Ok(U)
}
// CorsairBragiHidClient_setLighting @ 334
fn v_CorsairBragiHidClient_setLighting_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_next_217=c.slot(U);
c.assign(v_next_217,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_218,true,Some(this),&[v_next_217])])?)?;
}
Ok(U)
}
// CorsairBragiHidClient_stripProfileIndicatorOverride @ 497
fn v_CorsairBragiHidClient_stripProfileIndicatorOverride_274(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_275=Cell::new(U);
let v_required_276=Cell::new(U);
store(&v_slot_275,arg(args,0));
store(&v_required_276,arg(args,1));
{
let v_raw_277=Cell::new(U);
let v_stripped_278=Cell::new(U);
let v_confirmed_279=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("lastSettingsResourceId"))?,Null))){{

if c.truth(v_required_276.get()){return Err(c.new_(c.global("Error"),&[S("Onboard profile settings are unavailable to verify the Side keypad indicator.")])?);}
return Ok(c.obj(&[(S("stripped"),B(false)),
(S("backup"),Null)]));
}}
store(&v_raw_277,c.wait(c.method(this,S("readResource"),&[v_slot_275.get(),c.get(this,S("lastSettingsResourceId"))?])?)?);
if c.truth({let left=B(!c.truth(v_raw_277.get()));if !c.truth(left){B(!c.truth(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("profileSettings"),&[v_raw_277.get()])?))}else{left}}){{

if c.truth(v_required_276.get()){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Could not read onboard profile settings on resource 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[c.get(this,S("lastSettingsResourceId"))?,D(4.0)])?,S(".")])])?);
}}
return Ok(c.obj(&[(S("stripped"),B(false)),
(S("backup"),Null)]));
}}
store(&v_stripped_278,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("removeProfileSetting"),&[v_raw_277.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROFILE_INDICATOR_COLOR_SETTING")?])?);
if c.truth(B(!c.truth(v_stripped_278.get()))){return Ok(c.obj(&[(S("stripped"),B(false)),
(S("backup"),Null)]));}
let _=c.wait(c.method(this,S("writeResource"),&[v_slot_275.get(),c.get(this,S("lastSettingsResourceId"))?,v_stripped_278.get()])?)?;
store(&v_confirmed_279,c.wait(c.method(this,S("readResource"),&[v_slot_275.get(),c.get(this,S("lastSettingsResourceId"))?])?)?);
if c.truth({let left=B(!c.truth(v_confirmed_279.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"bytesEqual")?,U,&[v_confirmed_279.get(),v_stripped_278.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not retain the updated profile settings on resource 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[c.get(this,S("lastSettingsResourceId"))?,D(4.0)])?,S(".")])])?);
}}
return Ok(c.obj(&[(S("stripped"),B(true)),
(S("backup"),v_raw_277.get())]));
}
Ok(U)
}
// callback @ 524
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairBragiHidClient_restoreProfileSettingsBackup @ 521
fn v_CorsairBragiHidClient_restoreProfileSettingsBackup_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_281=Cell::new(U);
let v_backup_282=Cell::new(U);
store(&v_slot_281,arg(args,0));
store(&v_backup_282,arg(args,1));
{

if c.truth({let left=B(!c.truth(v_backup_282.get()));if !c.truth(left){B(c.eq(c.get(this,S("lastSettingsResourceId"))?,Null))}else{left}}){return Ok(U);}
let _=c.wait(c.method(c.method(this,S("writeResource"),&[v_slot_281.get(),c.get(this,S("lastSettingsResourceId"))?,v_backup_282.get()])?,S("catch"),&[c.func(v_callback_283,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 530
fn v_callback_290(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_285=caps[0];
let v_target_287=caps[1];


Ok(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setBrightness"),&[c.val(v_slot_285),c.val(v_target_287),c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("brightness"))?])?)
}
// CorsairBragiHidClient_writeBrightness @ 526
fn v_CorsairBragiHidClient_writeBrightness_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_285=c.slot(U);
let v_mouse_286=Cell::new(U);
let v_target_287=c.slot(U);
c.assign(v_slot_285,arg(args,0));
store(&v_mouse_286,arg(args,1));
c.assign(v_target_287,arg(args,2));
{
let v_raw_288=Cell::new(U);
let v_confirmed_289=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_target_287)])?));if !c.truth(left){B(c.cmp(c.val(v_target_287),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_target_287),D(100.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair lighting brightness must be an integer from 0 to 100 %, got "),c.val(v_target_287),S(".")])])?);
}}
let _=c.wait(c.method(this,S("sendWrite"),&[c.val(v_slot_285),v_mouse_286.get(),c.func(v_callback_290,false,Some(this),&[v_slot_285,v_target_287])])?)?;
store(&v_raw_288,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[c.val(v_slot_285),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("brightness"))?])?)?])?,S("value"))?);
store(&v_confirmed_289,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("brightnessPercent"),&[v_raw_288.get()])?);
if c.truth(B(!c.eq(v_confirmed_289.get(),c.val(v_target_287)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept lighting brightness "),{if c.truth(B(c.eq(v_confirmed_289.get(),Null))){c.concat(&[S("unknown ("),v_raw_288.get(),S(")")])}else{c.concat(&[S(""),v_confirmed_289.get(),S(" %")])}},S(" instead of "),c.val(v_target_287),S(" %.")])])?);
}}
let _={let obj=this;let key=S("lastBrightness");c.set(obj,key,v_confirmed_289.get())?};
if c.truth(B(c.cmp(v_confirmed_289.get(),D(0.0))>0.0)){let _={let obj=this;let key=S("lastNonZeroBrightness");c.set(obj,key,v_confirmed_289.get())?};}
}
Ok(U)
}
// CorsairBragiHidClient_reloadHardwareMode @ 546
fn v_CorsairBragiHidClient_reloadHardwareMode_291(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_292=Cell::new(U);
let v_sideColor_293=Cell::new(U);
store(&v_slot_292,arg(args,0));
store(&v_sideColor_293,arg(args,1));
{
let v_primaryError_294=Cell::new(U);
let v_mode_295=Cell::new(U);
store(&v_primaryError_294,Null);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setMode"),&[v_slot_292.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?;
if c.truth(B(!c.eq(v_sideColor_293.get(),U))){{

let _=c.wait(c.method(this,S("paintDirectSideLed"),&[v_slot_292.get(),v_sideColor_293.get()])?)?;
}}
let _=c.wait(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"delay")?,U,&[c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"HARDWARE_RELOAD_DELAY_MS")?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_296=Cell::new(U);store(&v_error_296,caught);{

let _={store(&v_primaryError_294,v_error_296.get())};
return Err(v_error_296.get());
}Ok(Flow::Next)})(),other=>other};{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setMode"),&[v_slot_292.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_restoreError_297=Cell::new(U);store(&v_restoreError_297,caught);{

if c.truth(B(c.eq(v_primaryError_294.get(),Null))){return Err(v_restoreError_297.get());}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_mode_295,c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[c.wait(c.method(this,S("get"),&[v_slot_292.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?])?,S("value"))?);
let _={let obj=this;let key=S("lastMode");c.set(obj,key,v_mode_295.get())?};
if c.truth(B(!c.eq(v_mode_295.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not return to hardware mode after updating lighting (mode "),v_mode_295.get(),S(").")])])?);
}}
}
Ok(U)
}
// callback @ 587
fn v_callback_307(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairBragiHidClient_paintDirectSideLed @ 575
fn v_CorsairBragiHidClient_paintDirectSideLed_298(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_299=Cell::new(U);
let v_sideColor_300=Cell::new(U);
store(&v_slot_299,arg(args,0));
store(&v_sideColor_300,arg(args,1));
{

let _=c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("openHandle"),&[v_slot_299.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_HANDLE")?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RESOURCE")?,S("directLighting"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RESOURCE")?,S("directLighting"))?,S("answer")])?)?;
{let result=(||->Result<Flow,V>{{
let v_base_301=Cell::new(U);
let v_side_302=Cell::new(U);
let v_dpi_303=Cell::new(U);
let v_frame_304=Cell::new(U);
store(&v_base_301,c.get(this,S("lastStaticColor"))?);
store(&v_side_302,{let left=v_sideColor_300.get();if left.nil(){S("#000000")}else{left}});
store(&v_dpi_303,c.get(this,S("lastActiveStageColor"))?);
store(&v_frame_304,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("directRgbFrame"),&[c.list(&[v_base_301.get(),v_base_301.get(),v_base_301.get(),v_side_302.get(),v_dpi_303.get()])])?);
{'v_loop_305: for elem in c.items(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("writeHandle"),&[v_slot_299.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_HANDLE")?,v_frame_304.get(),c.get(this,S("packetSize"))?])?)?{c.step()?;let v_packet_306=Cell::new(U);store(&v_packet_306,elem);'v_loop_305_next: {{

let _=c.wait(c.method(this,S("exchange"),&[v_packet_306.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RESOURCE")?,S("directLighting"))?,S("acknowledge")])?)?;
}}}}
}Ok(Flow::Next)})();{

let _=c.wait(c.method(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("closeHandle"),&[v_slot_299.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_HANDLE")?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RESOURCE")?,S("directLighting"))?,S("acknowledge")])?,S("catch"),&[c.func(v_callback_307,false,Some(this),&[])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 594
fn v_callback_350(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bits_351=Cell::new(U);
store(&v_bits_351,arg(args,0));
Ok({if c.truth(B(c.eq(v_bits_351.get(),Null))){Null}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("slots"),&[v_bits_351.get()])?}})
}
// callback @ 607
fn v_callback_353(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 610
fn v_callback_355(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mouse_312=caps[0];
let v_cableOnly_316=caps[1];
let v_slot_310=caps[2];
let v_modeBefore_315=caps[3];


Ok({if c.truth({let left='v_opt_356: {c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_356 U;}optional},S("onboardProfileFs"))?};if c.truth(left){B(!c.truth(c.val(v_cableOnly_316)))}else{left}}){c.wait(c.method(this,S("readOnboardProfileFor"),&[c.val(v_slot_310),c.val(v_mouse_312),c.val(v_modeBefore_315)])?)?}else{Null}})
}
// callback @ 660
fn v_callback_368(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_329=caps[0];
let v_entry_369=Cell::new(U);
store(&v_entry_369,arg(args,0));
Ok(B(c.eq(c.get(v_entry_369.get(),S("slot"))?,c.val(v_stage_329))))
}
// callback @ 682
fn v_callback_371(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_329=caps[0];
let v_entry_372=Cell::new(U);
store(&v_entry_372,arg(args,0));
Ok(B(c.eq(c.get(v_entry_372.get(),S("slot"))?,c.val(v_stage_329))))
}
// callback @ 715
fn v_callback_375(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_line_376=Cell::new(U);
store(&v_line_376,arg(args,0));
Ok(B(!c.eq(v_line_376.get(),Null)))
}
// callback @ 737
fn v_callback_383(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_384=Cell::new(U);
store(&v_entry_384,arg(args,0));
Ok(c.get(v_entry_384.get(),S("x"))?)
}
// callback @ 738
fn v_callback_385(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_386=Cell::new(U);
store(&v_entry_386,arg(args,0));
Ok(c.get(v_entry_386.get(),S("y"))?)
}
// callback @ 739
fn v_callback_387(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_388=Cell::new(U);
store(&v_entry_388,arg(args,0));
Ok(c.get(v_entry_388.get(),S("color"))?)
}
// CorsairBragiHidClient_readStatusDirect @ 590
fn v_CorsairBragiHidClient_readStatusDirect_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiver_309=Cell::new(U);
let v_slot_310=c.slot(U);
let v_productId_311=Cell::new(U);
let v_mouse_312=c.slot(U);
let v_name_313=Cell::new(U);
let v_firmware_314=Cell::new(U);
let v_modeBefore_315=c.slot(U);
let v_cableOnly_316=c.slot(U);
let v_readProfile_317=Cell::new(U);
let v_switchesMode_318=Cell::new(U);
let v_early_319=Cell::new(U);
let v_mode_320=Cell::new(U);
let v_polling_321=Cell::new(U);
let v_level_322=Cell::new(U);
let v_charge_323=Cell::new(U);
let v_liveDpiX_324=Cell::new(U);
let v_liveDpiY_325=Cell::new(U);
let v_extras_326=Cell::new(U);
let v_brightness_327=Cell::new(U);
let v_angle_328=Cell::new(U);
let v_stage_329=c.slot(U);
let v_liftRaw_330=Cell::new(U);
let v_brightnessPercent_331=Cell::new(U);
let v_angleSnapping_332=Cell::new(U);
let v_liftOffDistance_333=Cell::new(U);
let v_onboard_334=Cell::new(U);
let v_previousDedicated_335=Cell::new(U);
let v_nextLayers_336=Cell::new(U);
let v_activeStageEntry_337=Cell::new(U);
let v_dpiX_338=Cell::new(U);
let v_dpiY_339=Cell::new(U);
let v_software_340=Cell::new(U);
let v_restoring_341=Cell::new(U);
let v_verifiedWrites_342=Cell::new(U);
let v_writable_343=Cell::new(U);
let v_activeDpiStage_344=Cell::new(U);
let v_lightingZones_345=Cell::new(U);
let v_lighting_346=Cell::new(U);
let v_lines_347=Cell::new(U);
store(&v_receiver_309,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RECEIVERS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
c.assign(v_slot_310,D(0.0));
if c.truth(v_receiver_309.get()){{
let v_connected_348=Cell::new(U);
let v_picked_349=Cell::new(U);
store(&v_connected_348,c.wait(c.method(c.method(this,S("value"),&[D(0.0),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("slots"))?])?,S("then"),&[c.func(v_callback_350,false,Some(this),&[])])?)?);
store(&v_picked_349,c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"pickSlot")?,U,&[v_connected_348.get()])?);
if c.truth(B(c.eq(v_picked_349.get(),Null))){{

let _={let obj=this;let key=S("lastSlot");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("lastMouse");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastMode");c.set(obj,key,Null)?};
return Ok(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"identityOnly")?,U,&[v_receiver_309.get(),S("The receiver answered, but no mouse is connected to it. Wake the mouse (move it or click), then add it again.")])?);
}}
let _={c.assign(v_slot_310,v_picked_349.get())};
}}
store(&v_productId_311,c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("productId"))?])?)?);
c.assign(v_mouse_312,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[{let left=v_productId_311.get();if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}}])?);
store(&v_name_313,{let left='v_opt_352: {c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_352 U;}optional},S("name"))?};if left.nil(){{if c.truth(B(c.eq(v_productId_311.get(),Null))){{let left=v_receiver_309.get();if left.nil(){S("Corsair mouse")}else{left}}}else{c.concat(&[S("mouse 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[v_productId_311.get(),D(4.0)])?,S("")])}}}else{left}});
store(&v_firmware_314,c.wait(c.method(c.method(this,S("get"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("firmware"))?])?,S("then"),&[c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("firmware"))?,c.func(v_callback_353,false,Some(this),&[])])?)?);
c.assign(v_modeBefore_315,c.wait(c.method(this,S("reconcileOwedMode"),&[c.val(v_slot_310),c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?])?)?);
c.assign(v_cableOnly_316,{let left=B(c.eq('v_opt_354: {c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_354 U;}optional},S("writesCableOnly"))?},B(true)));if c.truth(left){B(!c.eq(v_receiver_309.get(),U))}else{left}});
store(&v_readProfile_317,c.func(v_callback_355,true,Some(this),&[v_mouse_312,v_cableOnly_316,v_slot_310,v_modeBefore_315]));
store(&v_switchesMode_318,B(c.eq('v_opt_357: {c.get({let optional=c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_357 U;}optional},S("resourceAccess"))?;if optional.nil(){break 'v_opt_357 U;}optional},S("softwareMode"))?},B(true))));
store(&v_early_319,{if c.truth(v_switchesMode_318.get()){c.wait(c.call(v_readProfile_317.get(),U,&[])?)?}else{Null}});
store(&v_mode_320,{if c.truth(c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[c.val(v_slot_310)])?){c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?}else{c.val(v_modeBefore_315)}});
store(&v_polling_321,c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("pollingRate"))?])?)?);
store(&v_level_322,c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("batteryLevel"))?])?)?);
store(&v_charge_323,c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("batteryStatus"))?])?)?);
store(&v_liveDpiX_324,c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?])?)?);
store(&v_liveDpiY_325,{if c.truth(B(c.eq(v_liveDpiX_324.get(),Null))){Null}else{c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?])?)?}});
store(&v_extras_326,{let left='v_opt_358: {c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_358 U;}optional},S("extraProperties"))?};if left.nil(){c.list(&[])}else{left}});
store(&v_brightness_327,{if c.truth(c.method(v_extras_326.get(),S("includes"),&[S("brightness")])?){c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("brightness"))?])?)?}else{Null}});
store(&v_angle_328,{if c.truth(c.method(v_extras_326.get(),S("includes"),&[S("angleSnapping")])?){c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("angleSnapping"))?])?)?}else{Null}});
c.assign(v_stage_329,{if c.truth(c.method(v_extras_326.get(),S("includes"),&[S("dpiStage")])?){c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?])?)?}else{Null}});
store(&v_liftRaw_330,{if c.truth(c.method(v_extras_326.get(),S("includes"),&[S("liftOffDistance")])?){c.wait(c.method(this,S("value"),&[c.val(v_slot_310),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("liftOffDistance"))?])?)?}else{Null}});
store(&v_brightnessPercent_331,{if c.truth(B(c.eq(v_brightness_327.get(),Null))){Null}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("brightnessPercent"),&[v_brightness_327.get()])?}});
store(&v_angleSnapping_332,{if c.truth(B(c.eq(v_angle_328.get(),Null))){Null}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("angleSnapping"),&[v_angle_328.get()])?}});
store(&v_liftOffDistance_333,{if c.truth(B(c.eq(v_liftRaw_330.get(),Null))){Null}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("liftOffDistance"),&[v_liftRaw_330.get()])?}});
store(&v_onboard_334,{if c.truth(v_switchesMode_318.get()){v_early_319.get()}else{c.wait(c.call(v_readProfile_317.get(),U,&[])?)?}});
let _={let obj=this;let key=S("lastSlot");c.set(obj,key,c.val(v_slot_310))?};
let _={let obj=this;let key=S("lastMouse");c.set(obj,key,{let left=c.val(v_mouse_312);if left.nil(){Null}else{left}})?};
let _={let obj=this;let key=S("lastMode");c.set(obj,key,v_mode_320.get())?};
let _={let obj=this;let key=S("lastStages");c.set(obj,key,{let left='v_opt_359: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_359 U;}optional},S("stages"))?};if left.nil(){c.list(&[])}else{left}})?};
let _={let obj=this;let key=S("lastSettingsResourceId");c.set(obj,key,{let left='v_opt_360: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_360 U;}optional},S("settingsResourceId"))?};if left.nil(){Null}else{left}})?};
store(&v_previousDedicated_335,c.new_(c.global("Map"),&[])?);
{'v_loop_361: for elem in c.items(c.get(this,S("lastLightingLayers"))?)?{c.step()?;let v_prev_362=Cell::new(U);store(&v_prev_362,elem);'v_loop_361_next: {{

if c.truth(B(!c.eq(c.get(v_prev_362.get(),S("dedicatedZoneId"))?,U))){let _=c.method(v_previousDedicated_335.get(),S("set"),&[c.get(v_prev_362.get(),S("resourceId"))?,c.get(v_prev_362.get(),S("dedicatedZoneId"))?])?;}
}}}}
store(&v_nextLayers_336,{let left='v_opt_363: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_363 U;}optional},S("lightingLayers"))?};if left.nil(){c.list(&[])}else{left}});
if c.truth(B(c.cmp(c.get(v_nextLayers_336.get(),S("length"))?,D(1.0))>0.0)){{

{'v_loop_364: for elem in c.items(v_nextLayers_336.get())?{c.step()?;let v_entry_365=Cell::new(U);store(&v_entry_365,elem);'v_loop_364_next: {{

if c.truth(B(c.eq(c.get(c.get(c.get(v_entry_365.get(),S("layer"))?,S("zones"))?,S("length"))?,D(1.0)))){{

let _={let obj=v_entry_365.get();let key=S("dedicatedZoneId");c.set(obj,key,c.get(c.get(c.get(v_entry_365.get(),S("layer"))?,S("zones"))?,D(0.0))?)?};
}}else{if c.truth({let left=B(c.eq(c.get(c.get(c.get(v_entry_365.get(),S("layer"))?,S("zones"))?,S("length"))?,D(0.0)));if c.truth(left){c.method(v_previousDedicated_335.get(),S("has"),&[c.get(v_entry_365.get(),S("resourceId"))?])?}else{left}}){{

let _={let obj=v_entry_365.get();let key=S("dedicatedZoneId");c.set(obj,key,c.method(v_previousDedicated_335.get(),S("get"),&[c.get(v_entry_365.get(),S("resourceId"))?])?)?};
}}}
}}}}
}}
let _={let obj=this;let key=S("lastLightingLayers");c.set(obj,key,v_nextLayers_336.get())?};
{'v_loop_366: for elem in c.items(c.get(this,S("lastLightingLayers"))?)?{c.step()?;let v_entry_367=Cell::new(U);store(&v_entry_367,elem);'v_loop_366_next: {{

if c.truth(B(c.eq(c.get(c.get(v_entry_367.get(),S("layer"))?,S("kind"))?,S("static")))){let _={let obj=this;let key=S("lastStaticColor");c.set(obj,key,c.get(c.get(v_entry_367.get(),S("layer"))?,S("color"))?)?};}
if c.truth(B(c.eq(c.get(c.get(v_entry_367.get(),S("layer"))?,S("kind"))?,S("spectrum")))){let _={let obj=this;let key=S("lastSpectrumSpeed");c.set(obj,key,c.get(c.get(v_entry_367.get(),S("layer"))?,S("speed"))?)?};}
}}}}
store(&v_activeStageEntry_337,{if c.truth(B(!c.eq(c.val(v_stage_329),Null))){c.method(c.get(this,S("lastStages"))?,S("find"),&[c.func(v_callback_368,false,Some(this),&[v_stage_329])])?}else{U}});
if c.truth(v_activeStageEntry_337.get()){let _={let obj=this;let key=S("lastActiveStageColor");c.set(obj,key,c.get(v_activeStageEntry_337.get(),S("color"))?)?};}
store(&v_dpiX_338,{let left=v_liveDpiX_324.get();if left.nil(){{if c.truth(v_activeStageEntry_337.get()){c.get(v_activeStageEntry_337.get(),S("x"))?}else{Null}}}else{left}});
store(&v_dpiY_339,{let left=v_liveDpiY_325.get();if left.nil(){{if c.truth(v_activeStageEntry_337.get()){c.get(v_activeStageEntry_337.get(),S("y"))?}else{Null}}}else{left}});
if c.truth({let left={let left=B(c.eq(c.get(this,S("lastSideColor"))?,Null));if c.truth(left){'v_opt_370: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_370 U;}optional},S("profileIndicatorColor"))?}}else{left}};if c.truth(left){B(!c.eq(c.get(v_onboard_334.get(),S("profileIndicatorColor"))?,S("#000000")))}else{left}}){{

let _={let obj=this;let key=S("lastSideColor");c.set(obj,key,c.get(v_onboard_334.get(),S("profileIndicatorColor"))?)?};
let _={let obj=this;let key=S("lastNonZeroSideColor");c.set(obj,key,c.get(v_onboard_334.get(),S("profileIndicatorColor"))?)?};
}}
if c.truth(B(!c.eq(v_brightnessPercent_331.get(),Null))){{

let _={let obj=this;let key=S("lastBrightness");c.set(obj,key,v_brightnessPercent_331.get())?};
if c.truth(B(c.cmp(v_brightnessPercent_331.get(),D(0.0))>0.0)){let _={let obj=this;let key=S("lastNonZeroBrightness");c.set(obj,key,v_brightnessPercent_331.get())?};}
}}
store(&v_software_340,B(c.eq(v_mode_320.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?)));
store(&v_restoring_341,{let left=v_software_340.get();if c.truth(left){c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[c.val(v_slot_310)])?}else{left}});
store(&v_verifiedWrites_342,c.method(this,S("writesFor"),&[c.val(v_mouse_312)])?);
store(&v_writable_343,{let left={let left=B(c.cmp(c.get(v_verifiedWrites_342.get(),S("length"))?,D(0.0))>0.0);if c.truth(left){B(!c.eq(v_dpiX_338.get(),Null))}else{left}};if c.truth(left){B(!c.truth(v_software_340.get()))}else{left}});
store(&v_activeDpiStage_344,{if c.truth({let left={let left=B(!c.eq(c.val(v_stage_329),Null));if c.truth(left){v_onboard_334.get()}else{left}};if c.truth(left){B(c.cmp(c.get(c.get(v_onboard_334.get(),S("stages"))?,S("length"))?,D(0.0))>0.0)}else{left}}){c.method(c.get(v_onboard_334.get(),S("stages"))?,S("findIndex"),&[c.func(v_callback_371,false,Some(this),&[v_stage_329])])?}else{D(-c.num(D(1.0)))}});
store(&v_lightingZones_345,{if c.truth({let left={let left={let left={let left=v_writable_343.get();if c.truth(left){B(!c.eq(v_brightnessPercent_331.get(),Null))}else{left}};if c.truth(left){c.method(v_verifiedWrites_342.get(),S("includes"),&[S("lighting")])?}else{left}};if c.truth(left){'v_opt_373: {c.get({let optional=c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_373 U;}optional},S("lightingZones"))?;if optional.nil(){break 'v_opt_373 U;}optional},S("length"))?}}else{left}};if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastLightingLayers"))?,S("length"))?,D(0.0))>0.0)}else{left}}){c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"buildLightingZones")?,U,&[c.get(c.val(v_mouse_312),S("lightingZones"))?,c.get(this,S("lastLightingLayers"))?,v_brightnessPercent_331.get(),c.get(this,S("lastStaticColor"))?,c.get(this,S("lastSpectrumSpeed"))?,c.get(this,S("lastSideColor"))?,c.get(this,S("lastNonZeroSideColor"))?])?}else{U}});
store(&v_lighting_346,{if c.truth(v_lightingZones_345.get()){c.get(v_lightingZones_345.get(),D(0.0))?}else{{if c.truth({let left={let left=v_writable_343.get();if c.truth(left){B(!c.eq(v_brightnessPercent_331.get(),Null))}else{left}};if c.truth(left){c.method(v_verifiedWrites_342.get(),S("includes"),&[S("brightness")])?}else{left}}){c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.list(&[S("Off"),S("Static")])),
(S("mode"),{if c.truth(B(c.eq(v_brightnessPercent_331.get(),D(0.0)))){S("Off")}else{S("Static")}}),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null),
(S("brightness"),v_brightnessPercent_331.get()),
(S("brightnessLevels"),c.list(&{let mut v_v_374=Vec::new();v_v_374.extend(c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_BRIGHTNESS_LEVELS")?)?);v_v_374}))])}else{U}}}});
store(&v_lines_347,c.method(c.list(&[{if c.truth(v_firmware_314.get()){c.concat(&[S("Firmware "),v_firmware_314.get(),S("")])}else{Null}},{if c.truth(B(c.eq(v_mode_320.get(),Null))){Null}else{c.concat(&[S("Mode: "),{if c.truth(v_software_340.get()){{if c.truth(v_restoring_341.get()){S("software (this app is returning the mouse to hardware mode)")}else{S("software (iCUE is driving the mouse)")}}}else{{if c.truth(B(c.eq(v_mode_320.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){S("hardware (onboard settings)")}else{c.concat(&[S("unknown ("),v_mode_320.get(),S(")")])}}}},S("")])}},{if c.truth(B(c.eq(v_productId_311.get(),Null))){Null}else{c.concat(&[S("Product id 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[v_productId_311.get(),D(4.0)])?,S(""),{if c.truth(v_receiver_309.get()){c.concat(&[S(" in receiver slot "),c.val(v_slot_310),S("")])}else{S("")}},S("")])}},{if c.truth('v_opt_377: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_377 U;}optional},S("profileName"))?}){c.concat(&[S("Onboard profile: "),c.get(v_onboard_334.get(),S("profileName"))?,S("")])}else{Null}},{if c.truth(B(c.eq(v_brightnessPercent_331.get(),Null))){Null}else{c.concat(&[S("Lighting brightness "),v_brightnessPercent_331.get(),S(" %")])}},{if c.truth(B(c.eq(c.val(v_stage_329),Null))){Null}else{c.concat(&[S("Active DPI stage "),c.add(c.val(v_stage_329),D(1.0)),S("")])}},{if c.truth('v_opt_378: {c.get({let optional=v_onboard_334.get();if optional.nil(){break 'v_opt_378 U;}optional},S("sniper"))?}){c.concat(&[S("Sniper "),c.get(c.get(v_onboard_334.get(),S("sniper"))?,S("x"))?,S(" "),c.get(c.get(v_onboard_334.get(),S("sniper"))?,S("color"))?,S("")])}else{Null}}]),S("filter"),&[c.func(v_callback_375,false,Some(this),&[])])?);
return Ok({let v_obj_379=c.obj(&[]);c.set(v_obj_379,S("brand"),S("Corsair"))?;
c.set(v_obj_379,S("name"),v_name_313.get())?;
c.set(v_obj_379,S("batteryPercent"),{if c.truth(B(c.eq(v_level_322.get(),Null))){Null}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("batteryPercent"),&[v_level_322.get()])?}})?;
c.set(v_obj_379,S("batteryState"),{if c.truth(B(c.eq(v_charge_323.get(),Null))){S("Unknown")}else{c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("batteryState"),&[v_charge_323.get()])?}})?;
c.set(v_obj_379,S("dpi"),{let left=v_dpiX_338.get();if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_379,S("dpiY"),{let left={let left=v_dpiY_339.get();if left.nil(){v_dpiX_338.get()}else{left}};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_379,S("supportsSeparateDpiAxes"),{let left=B(!c.truth(c.method(v_verifiedWrites_342.get(),S("includes"),&[S("dpiStageValue")])?));if !c.truth(left){c.method(v_verifiedWrites_342.get(),S("includes"),&[S("dpi")])?}else{left}})?;
c.set(v_obj_379,S("pollingRateHz"),{if c.truth(B(c.eq(v_polling_321.get(),Null))){D(0.0)}else{{let left=c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("pollingRateHz"),&[v_polling_321.get()])?;if left.nil(){D(0.0)}else{left}}}})?;
c.set(v_obj_379,S("supportedPollingRates"),c.list(&{let mut v_v_380=Vec::new();v_v_380.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SUPPORTED_POLLING_RATES")?)?);v_v_380}))?;
c.set(v_obj_379,S("activeProfile"),Null)?;
c.set(v_obj_379,S("deviceMode"),{if c.truth(B(c.eq(v_mode_320.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){S("Onboard")}else{{if c.truth(v_software_340.get()){S("Host")}else{S("Unknown")}}}})?;
c.set(v_obj_379,S("connectionType"),{if c.truth(v_receiver_309.get()){S("Wireless")}else{S("Wired")}})?;
c.set(v_obj_379,S("connectionDetail"),{let left=v_receiver_309.get();if left.nil(){S("USB")}else{left}})?;
c.set(v_obj_379,S("liftOffDistance"),v_liftOffDistance_333.get())?;
c.copy(v_obj_379,{if c.truth({let left=B(!c.eq(v_liftOffDistance_333.get(),Null));if c.truth(left){c.method(v_verifiedWrites_342.get(),S("includes"),&[S("liftOffDistance")])?}else{left}}){c.obj(&[(S("supportedLiftOffDistances"),c.list(&{let mut v_v_381=Vec::new();v_v_381.extend(c.items(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"SUPPORTED_LIFT_OFF_DISTANCES")?)?);v_v_381}))])}else{c.obj(&[])}})?;
c.copy(v_obj_379,{if c.truth({let left=v_onboard_334.get();if c.truth(left){B(c.cmp(c.get(c.get(v_onboard_334.get(),S("stages"))?,S("length"))?,D(0.0))>0.0)}else{left}}){{let v_obj_382=c.obj(&[]);c.set(v_obj_382,S("dpiStages"),c.method(c.get(v_onboard_334.get(),S("stages"))?,S("map"),&[c.func(v_callback_383,false,Some(this),&[])])?)?;
c.set(v_obj_382,S("dpiStagesY"),c.method(c.get(v_onboard_334.get(),S("stages"))?,S("map"),&[c.func(v_callback_385,false,Some(this),&[])])?)?;
c.set(v_obj_382,S("dpiStageColors"),c.method(c.get(v_onboard_334.get(),S("stages"))?,S("map"),&[c.func(v_callback_387,false,Some(this),&[])])?)?;
c.copy(v_obj_382,{if c.truth(B(c.cmp(v_activeDpiStage_344.get(),D(0.0))>=0.0)){c.obj(&[(S("activeDpiStage"),v_activeDpiStage_344.get())])}else{c.obj(&[])}})?;v_obj_382}}else{c.obj(&[])}})?;
c.copy(v_obj_379,{if c.truth(B(c.eq(v_angleSnapping_332.get(),Null))){c.obj(&[])}else{c.obj(&[(S("angleSnapping"),v_angleSnapping_332.get())])}})?;
c.copy(v_obj_379,{if c.truth(v_lighting_346.get()){c.obj(&[(S("lighting"),v_lighting_346.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_379,{if c.truth(v_lightingZones_345.get()){c.obj(&[(S("lightingZones"),v_lightingZones_345.get())])}else{c.obj(&[])}})?;
c.set(v_obj_379,S("firmware"),v_lines_347.get())?;
c.set(v_obj_379,S("ui"),{if c.truth(v_writable_343.get()){{let v_obj_389=c.obj(&[]);c.set(v_obj_389,S("family"),S("corsair-bragi"))?;
c.set(v_obj_389,S("settingsReady"),B(true))?;
c.set(v_obj_389,S("valuesVerified"),B(true))?;
c.set(v_obj_389,S("pollingReadOnly"),B(true))?;
c.set(v_obj_389,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_389,S("hideMotionSync"),B(true))?;
c.set(v_obj_389,S("hideRippleControl"),B(true))?;
c.set(v_obj_389,S("hideSleepCard"),B(true))?;
c.set(v_obj_389,S("hideSignalCard"),B(true))?;
c.set(v_obj_389,S("hideAdvancedLighting"),B(true))?;
c.set(v_obj_389,S("showAdvancedSection"),B(true))?;
c.copy(v_obj_389,{if c.truth({let left=v_onboard_334.get();if c.truth(left){B(c.cmp(c.get(c.get(v_onboard_334.get(),S("stages"))?,S("length"))?,D(0.0))>0.0)}else{left}}){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(c.get(v_onboard_334.get(),S("stages"))?,S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(c.val(v_mouse_312),S("dpiMin"))?),
(S("maxDpi"),c.get(c.val(v_mouse_312),S("dpiMax"))?),
(S("stepDpi"),c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"DPI_OPTION_STEP")?)]))])}else{c.obj(&[])}})?;
c.set(v_obj_389,S("pollingNote"),S("Changing the polling rate makes the mouse re-enumerate; use iCUE for that until reconnect handling lands."))?;
c.set(v_obj_389,S("defaultDisplayName"),c.concat(&[S("Corsair "),v_name_313.get(),S("")]))?;
c.set(v_obj_389,S("statusNote"),{if c.truth(c.get(c.val(v_mouse_312),S("writesNeedSoftwareMode"))?){S("Lighting brightness and onboard DPI stages can be changed here. Polling rate is read-only for now.")}else{S("Lift-off distance, angle snapping and lighting brightness are stored on the mouse. Live DPI changes are lost when the mouse is unplugged.")}})?;v_obj_389}}else{c.obj(&[(S("family"),S("corsair-bragi")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(!c.eq(v_dpiX_338.get(),Null))),
(S("defaultDisplayName"),c.concat(&[S("Corsair "),v_name_313.get(),S("")])),
(S("statusNote"),{if c.truth(B(c.eq(v_dpiX_338.get(),Null))){S("Identified the mouse, but it did not answer the DPI read. Close iCUE, reconnect the mouse, and add it again.")}else{{if c.truth(v_software_340.get()){S("Read-only while iCUE has the mouse in software mode. Close iCUE to change settings here.")}else{{if c.truth({let left='v_opt_390: {c.get({let optional=c.val(v_mouse_312);if optional.nil(){break 'v_opt_390 U;}optional},S("writesCableOnly"))?};if c.truth(left){v_receiver_309.get()}else{left}}){S("Read-only through the receiver. Connect the mouse with its cable to change settings.")}else{{if c.truth(B(c.cmp(c.get(v_extras_326.get(),S("length"))?,D(0.0))>0.0)){S("Read-only for now: DPI, polling rate, brightness and angle snapping are read from the mouse but cannot be changed here yet.")}else{S("Read-only for now: DPI, polling rate and battery are read from the mouse but cannot be changed here yet.")}}}}}}}})])}})?;v_obj_379});
}
Ok(U)
}
// callback @ 821
fn v_callback_404(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_slot_392=caps[0];


Ok(c.method(this,S("readOnboardProfile"),&[c.val(v_slot_392)])?)
}
// CorsairBragiHidClient_readOnboardProfileFor @ 801
fn v_CorsairBragiHidClient_readOnboardProfileFor_391(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_392=c.slot(U);
let v_mouse_393=Cell::new(U);
let v_mode_394=Cell::new(U);
c.assign(v_slot_392,arg(args,0));
store(&v_mouse_393,arg(args,1));
store(&v_mode_394,arg(args,2));
{
let v_access_395=Cell::new(U);
let v_cached_396=Cell::new(U);
let v_read_397=Cell::new(U);
let v_value_398=Cell::new(U);
let v_failures_399=Cell::new(U);
store(&v_access_395,c.get(v_mouse_393.get(),S("resourceAccess"))?);
let _={let obj=this;let key=S("resourceHandle");c.set(obj,key,{let left='v_opt_400: {c.get({let optional=v_access_395.get();if optional.nil(){break 'v_opt_400 U;}optional},S("handle"))?};if left.nil(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_GENERIC_HANDLE")?}else{left}})?};
let _={let obj=this;let key=S("strictResourceClose");c.set(obj,key,B(!c.eq(v_access_395.get(),U)))?};
let _={let obj=this;let key=S("profileLayout");c.set(obj,key,c.get(v_mouse_393.get(),S("profileLayout"))?)?};
let _={let obj=this;let key=S("profileHeaderId");c.set(obj,key,c.get(v_mouse_393.get(),S("profileHeaderId"))?)?};
let _={let obj=this;let key=S("readLighting");c.set(obj,key,B(c.cmp({let left='v_opt_401: {c.get({let optional=c.get(v_mouse_393.get(),S("lightingZones"))?;if optional.nil(){break 'v_opt_401 U;}optional},S("length"))?};if left.nil(){D(0.0)}else{left}},D(0.0))>0.0))?};
if c.truth(B(!c.truth('v_opt_402: {c.get({let optional=v_access_395.get();if optional.nil(){break 'v_opt_402 U;}optional},S("softwareMode"))?}))){return Ok(c.wait(c.method(this,S("readOnboardProfile"),&[c.val(v_slot_392)])?)?);}
if c.truth(B(!c.eq(v_mode_394.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){return Ok(Null);}
store(&v_cached_396,{if c.truth(B(c.eq('v_opt_403: {c.get({let optional=c.get(this,S("onboardCache"))?;if optional.nil(){break 'v_opt_403 U;}optional},S("slot"))?},c.val(v_slot_392)))){c.get(this,S("onboardCache"))?}else{Null}});
if c.truth({let left={let left=v_cached_396.get();if c.truth(left){c.get(v_mouse_393.get(),S("writesNeedSoftwareMode"))?}else{left}};if c.truth(left){{let left=c.get(v_cached_396.get(),S("ok"))?;if !c.truth(left){B(c.cmp(c.get(v_cached_396.get(),S("failures"))?,c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"ONBOARD_MODE_SWITCH_ATTEMPTS")?)>=0.0)}else{left}}}else{left}}){return Ok(c.get(v_cached_396.get(),S("value"))?);}
if c.truth({let left=v_cached_396.get();if c.truth(left){B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(c.get(v_cached_396.get(),S("at"))?)),{if c.truth(c.get(v_cached_396.get(),S("ok"))?){c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"ONBOARD_CACHE_MS")?}else{c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"ONBOARD_RETRY_MS")?}})<0.0)}else{left}}){return Ok(c.get(v_cached_396.get(),S("value"))?);}
store(&v_read_397,Null);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_read_397,c.wait(c.method(this,S("withSoftwareMode"),&[c.val(v_slot_392),c.func(v_callback_404,false,Some(this),&[v_slot_392])])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_value_398,{let left={let left=v_read_397.get();if left.nil(){'v_opt_405: {c.get({let optional=v_cached_396.get();if optional.nil(){break 'v_opt_405 U;}optional},S("value"))?}}else{left}};if left.nil(){Null}else{left}});
store(&v_failures_399,{if c.truth(B(!c.eq(v_read_397.get(),Null))){D(0.0)}else{c.add({let left='v_opt_406: {c.get({let optional=v_cached_396.get();if optional.nil(){break 'v_opt_406 U;}optional},S("failures"))?};if left.nil(){D(0.0)}else{left}},D(1.0))}});
let _={let obj=this;let key=S("onboardCache");c.set(obj,key,c.obj(&[(S("at"),c.method(c.global("Date"),S("now"),&[])?),
(S("slot"),c.val(v_slot_392)),
(S("value"),v_value_398.get()),
(S("ok"),B(!c.eq(v_read_397.get(),Null))),
(S("failures"),v_failures_399.get())]))?};
return Ok(v_value_398.get());
}
Ok(U)
}
// CorsairBragiHidClient_withSoftwareMode @ 837
fn v_CorsairBragiHidClient_withSoftwareMode_407(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_408=Cell::new(U);
let v_fn_409=Cell::new(U);
store(&v_slot_408,arg(args,0));
store(&v_fn_409,arg(args,1));
{

let _=c.method(c.get(this,S("softwareModeOwed"))?,S("add"),&[v_slot_408.get()])?;
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setMode"),&[v_slot_408.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?;
return Ok(Flow::Return(c.wait(c.call(v_fn_409.get(),U,&[])?)?));
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("restoreHardwareMode"),&[v_slot_408.get()])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 849
fn v_callback_413(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairBragiHidClient_restoreHardwareMode @ 848
fn v_CorsairBragiHidClient_restoreHardwareMode_410(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_411=Cell::new(U);
store(&v_slot_411,arg(args,0));
{
let v_mode_412=Cell::new(U);
let _=c.wait(c.method(c.method(this,S("set"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("setMode"),&[v_slot_411.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?,c.get(this,S("packetSize"))?])?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?,S("catch"),&[c.func(v_callback_413,false,Some(this),&[])])?)?;
store(&v_mode_412,c.wait(c.method(this,S("value"),&[v_slot_411.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?);
if c.truth(B(!c.eq(v_mode_412.get(),Null))){let _={let obj=this;let key=S("lastMode");c.set(obj,key,v_mode_412.get())?};}
if c.truth(B(c.eq(v_mode_412.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){let _=c.method(c.get(this,S("softwareModeOwed"))?,S("delete"),&[v_slot_411.get()])?;}
return Ok(v_mode_412.get());
}
Ok(U)
}
// CorsairBragiHidClient_reconcileOwedMode @ 862
fn v_CorsairBragiHidClient_reconcileOwedMode_414(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_415=Cell::new(U);
let v_mode_416=Cell::new(U);
store(&v_slot_415,arg(args,0));
store(&v_mode_416,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[v_slot_415.get()])?))){return Ok(v_mode_416.get());}
if c.truth(B(c.eq(v_mode_416.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){{

let _=c.method(c.get(this,S("softwareModeOwed"))?,S("delete"),&[v_slot_415.get()])?;
return Ok(v_mode_416.get());
}}
return Ok({let left=c.wait(c.method(this,S("restoreHardwareMode"),&[v_slot_415.get()])?)?;if left.nil(){v_mode_416.get()}else{left}});
}
Ok(U)
}
// CorsairBragiHidClient_softwareModeMessage @ 871
fn v_CorsairBragiHidClient_softwareModeMessage_417(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_418=Cell::new(U);
store(&v_slot_418,arg(args,0));
{

return Ok({if c.truth(c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[v_slot_418.get()])?){S("This app could not return the mouse to hardware mode yet. Try again in a moment.")}else{S("iCUE has the mouse in software mode. Close iCUE before changing settings here.")}});
}
Ok(U)
}
// CorsairBragiHidClient_readOnboardProfile @ 881
fn v_CorsairBragiHidClient_readOnboardProfile_419(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_420=Cell::new(U);
store(&v_slot_420,arg(args,0));
{
let v_profileIds_421=Cell::new(U);
let v_activeHeader_422=Cell::new(U);
let v_unreadableHeader_423=Cell::new(U);
let v_settingsData_424=Cell::new(U);
let v_parsed_425=Cell::new(U);
let v_lightingLayers_426=Cell::new(U);
store(&v_profileIds_421,U);
if c.truth(B(!c.eq(c.get(this,S("profileHeaderId"))?,U))){{

let _={store(&v_profileIds_421,c.list(&[c.get(this,S("profileHeaderId"))?]))};
}}else{{
let v_listData_427=Cell::new(U);
store(&v_listData_427,c.wait(c.method(this,S("readResource"),&[v_slot_420.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RESOURCE")?,S("profileList"))?])?)?);
if c.truth(B(!c.truth(v_listData_427.get()))){return Ok(Null);}
let _={store(&v_profileIds_421,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("profileList"),&[v_listData_427.get()])?)};
}}
if c.truth(B(c.eq(c.get(v_profileIds_421.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_activeHeader_422,Null);
store(&v_unreadableHeader_423,B(false));
{'v_loop_428: for elem in c.items(v_profileIds_421.get())?{c.step()?;let v_profileId_429=Cell::new(U);store(&v_profileId_429,elem);'v_loop_428_next: {{
let v_headerData_430=Cell::new(U);
let v_header_431=Cell::new(U);
if c.truth(B(c.eq(v_profileId_429.get(),D(0.0)))){break 'v_loop_428_next;}
store(&v_headerData_430,c.wait(c.method(this,S("readResource"),&[v_slot_420.get(),v_profileId_429.get()])?)?);
if c.truth(B(!c.truth(v_headerData_430.get()))){{

let _={store(&v_unreadableHeader_423,B(true))};
break 'v_loop_428_next;
}}
store(&v_header_431,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("profileHeader"),&[v_headerData_430.get()])?);
if c.truth(B(!c.truth(v_header_431.get()))){{

let _={store(&v_unreadableHeader_423,B(true))};
break 'v_loop_428_next;
}}
if c.truth({let left=B(!c.truth(v_activeHeader_422.get()));if !c.truth(left){B(!c.eq(c.get(v_header_431.get(),S("activeFlag"))?,D(0.0)))}else{left}}){{

let _={store(&v_activeHeader_422,v_header_431.get())};
if c.truth(B(!c.eq(c.get(v_header_431.get(),S("activeFlag"))?,D(0.0)))){break 'v_loop_428;}
}}
}}}}
if c.truth({let left=B(!c.truth(v_activeHeader_422.get()));if !c.truth(left){B(c.eq(c.get(v_activeHeader_422.get(),S("settingsId"))?,D(0.0)))}else{left}}){return Ok(Null);}
if c.truth({let left=v_unreadableHeader_423.get();if c.truth(left){B(c.eq(c.get(v_activeHeader_422.get(),S("activeFlag"))?,D(0.0)))}else{left}}){return Ok(Null);}
store(&v_settingsData_424,c.wait(c.method(this,S("readResource"),&[v_slot_420.get(),c.get(v_activeHeader_422.get(),S("settingsId"))?])?)?);
store(&v_parsed_425,{if c.truth(v_settingsData_424.get()){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("profileSettings"),&[v_settingsData_424.get(),c.get(this,S("profileLayout"))?])?}else{Null}});
store(&v_lightingLayers_426,c.list(&[]));
if c.truth({let left=B(!c.eq(c.get(v_activeHeader_422.get(),S("lightingListId"))?,D(0.0)));if c.truth(left){c.get(this,S("readLighting"))?}else{left}}){{
let v_listBytes_432=Cell::new(U);
let v_entries_433=Cell::new(U);
store(&v_listBytes_432,c.wait(c.method(this,S("readResource"),&[v_slot_420.get(),c.get(v_activeHeader_422.get(),S("lightingListId"))?])?)?);
store(&v_entries_433,{if c.truth(v_listBytes_432.get()){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("lightingList"),&[v_listBytes_432.get()])?}else{c.list(&[])}});
{'v_loop_434: for elem in c.items(v_entries_433.get())?{c.step()?;let v_entry_435=Cell::new(U);store(&v_entry_435,elem);'v_loop_434_next: {{
let v_layerBytes_436=Cell::new(U);
let v_layer_437=Cell::new(U);
if c.truth(B(c.eq(c.get(v_entry_435.get(),S("resourceId"))?,D(0.0)))){break 'v_loop_434_next;}
store(&v_layerBytes_436,c.wait(c.method(this,S("readResource"),&[v_slot_420.get(),c.get(v_entry_435.get(),S("resourceId"))?])?)?);
store(&v_layer_437,{if c.truth(v_layerBytes_436.get()){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("lightingLayer"),&[v_layerBytes_436.get()])?}else{Null}});
if c.truth(v_layer_437.get()){let _=c.method(v_lightingLayers_426.get(),S("push"),&[c.obj(&[(S("resourceId"),c.get(v_entry_435.get(),S("resourceId"))?),
(S("layer"),v_layer_437.get())])])?;}
}}}}
}}
if c.truth({let left=B(!c.truth(v_parsed_425.get()));if c.truth(left){B(c.eq(c.get(v_lightingLayers_426.get(),S("length"))?,D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("profileName"),{let left=c.get(v_activeHeader_422.get(),S("name"))?;if !c.truth(left){Null}else{left}}),
(S("settingsResourceId"),{let left=c.get(v_activeHeader_422.get(),S("settingsId"))?;if !c.truth(left){Null}else{left}}),
(S("profileIndicatorColor"),{let left='v_opt_438: {c.get({let optional=v_parsed_425.get();if optional.nil(){break 'v_opt_438 U;}optional},S("profileIndicatorColor"))?};if left.nil(){Null}else{left}}),
(S("stages"),{let left='v_opt_439: {c.get({let optional=v_parsed_425.get();if optional.nil(){break 'v_opt_439 U;}optional},S("stages"))?};if left.nil(){c.list(&[])}else{left}}),
(S("sniper"),{let left='v_opt_440: {c.get({let optional=v_parsed_425.get();if optional.nil(){break 'v_opt_440 U;}optional},S("sniper"))?};if left.nil(){Null}else{left}}),
(S("lightingLayers"),v_lightingLayers_426.get())]));
}
Ok(U)
}
// callback @ 956
fn v_callback_448(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairBragiHidClient_writeResource @ 947
fn v_CorsairBragiHidClient_writeResource_441(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_442=Cell::new(U);
let v_resourceId_443=Cell::new(U);
let v_data_444=Cell::new(U);
store(&v_slot_442,arg(args,0));
store(&v_resourceId_443,arg(args,1));
store(&v_data_444,arg(args,2));
{
let v_handle_445=Cell::new(U);
store(&v_handle_445,c.get(this,S("resourceHandle"))?);
let _=c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("openHandle"),&[v_slot_442.get(),v_handle_445.get(),v_resourceId_443.get(),c.get(this,S("packetSize"))?])?,v_resourceId_443.get(),S("answer")])?)?;
{let result=(||->Result<Flow,V>{{

{'v_loop_446: for elem in c.items(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("writeHandle"),&[v_slot_442.get(),v_handle_445.get(),v_data_444.get(),c.get(this,S("packetSize"))?])?)?{c.step()?;let v_packet_447=Cell::new(U);store(&v_packet_447,elem);'v_loop_446_next: {{

let _=c.wait(c.method(this,S("exchange"),&[v_packet_447.get(),v_resourceId_443.get(),S("acknowledge")])?)?;
}}}}
}Ok(Flow::Next)})();{

let _=c.wait(c.method(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("closeHandle"),&[v_slot_442.get(),v_handle_445.get(),c.get(this,S("packetSize"))?])?,v_resourceId_443.get(),S("acknowledge")])?,S("catch"),&[c.func(v_callback_448,false,Some(this),&[])])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 962
fn v_callback_456(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// callback @ 962
fn v_callback_457(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(false))
}
// CorsairBragiHidClient_readResource @ 960
fn v_CorsairBragiHidClient_readResource_449(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_450=Cell::new(U);
let v_resourceId_451=Cell::new(U);
store(&v_slot_450,arg(args,0));
store(&v_resourceId_451,arg(args,1));
{
let v_handle_452=Cell::new(U);
let v_opened_453=Cell::new(U);
let v_data_454=Cell::new(U);
let v_closed_455=Cell::new(U);
store(&v_handle_452,c.get(this,S("resourceHandle"))?);
store(&v_opened_453,c.wait(c.method(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("openHandle"),&[v_slot_450.get(),v_handle_452.get(),v_resourceId_451.get(),c.get(this,S("packetSize"))?])?,v_resourceId_451.get(),S("answer")])?,S("then"),&[c.func(v_callback_456,false,Some(this),&[]),c.func(v_callback_457,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_opened_453.get()))){return Ok(Null);}
store(&v_data_454,c.wait(c.method(this,S("readOpenHandle"),&[v_slot_450.get(),v_handle_452.get(),v_resourceId_451.get()])?)?);
store(&v_closed_455,c.wait(c.method(this,S("closeResource"),&[v_slot_450.get(),v_handle_452.get(),v_resourceId_451.get()])?)?);
if c.truth({let left=B(!c.truth(v_closed_455.get()));if c.truth(left){c.get(this,S("strictResourceClose"))?}else{left}}){return Ok(Null);}
return Ok(v_data_454.get());
}
Ok(U)
}
// CorsairBragiHidClient_readOpenHandle @ 974
fn v_CorsairBragiHidClient_readOpenHandle_458(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_459=Cell::new(U);
let v_handle_460=Cell::new(U);
let v_resourceId_461=Cell::new(U);
store(&v_slot_459,arg(args,0));
store(&v_handle_460,arg(args,1));
store(&v_resourceId_461,arg(args,2));
{

{let result=match (||->Result<Flow,V>{{
let v_probeReply_462=Cell::new(U);
let v_size_463=Cell::new(U);
let v_out_464=Cell::new(U);
let v_offset_465=Cell::new(U);
let v_maxChunk_466=Cell::new(U);
store(&v_probeReply_462,c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("probeHandle"),&[v_slot_459.get(),v_handle_460.get(),c.get(this,S("packetSize"))?])?,v_resourceId_461.get(),S("answer")])?)?);
store(&v_size_463,c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("handleSize"),&[v_probeReply_462.get()])?);
if c.truth({let left=B(c.eq(v_size_463.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_size_463.get(),c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"MAX_ONBOARD_RESOURCE_BYTES")?)>0.0)}else{left}}){return Ok(Flow::Return(Null));}
store(&v_out_464,c.new_(c.global("Uint8Array"),&[v_size_463.get()])?);
store(&v_offset_465,D(0.0));
store(&v_maxChunk_466,c.method(c.global("Math"),S("max"),&[D(1.0),D(c.num(c.get(this,S("packetSize"))?)-c.num(D(3.0)))])?);
{'v_loop_467: while c.truth(B(c.cmp(v_offset_465.get(),v_size_463.get())<0.0)){c.step()?;'v_loop_467_next: {{
let v_chunkReply_468=Cell::new(U);
let v_take_469=Cell::new(U);
store(&v_chunkReply_468,c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("readHandle"),&[v_slot_459.get(),v_handle_460.get(),c.get(this,S("packetSize"))?])?,v_resourceId_461.get(),S("answer")])?)?);
store(&v_take_469,c.method(c.global("Math"),S("min"),&[D(c.num(v_size_463.get())-c.num(v_offset_465.get())),c.method(c.global("Math"),S("min"),&[v_maxChunk_466.get(),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(v_chunkReply_468.get(),S("length"))?)-c.num(D(3.0)))])?])?])?);
if c.truth(B(c.eq(v_take_469.get(),D(0.0)))){return Ok(Flow::Return(Null));}
let _=c.method(v_out_464.get(),S("set"),&[c.method(v_chunkReply_468.get(),S("subarray"),&[D(3.0),c.add(D(3.0),v_take_469.get())])?,v_offset_465.get()])?;
let _={let old=v_offset_465.get();let new=c.add(old,v_take_469.get());store(&v_offset_465,new);new};
}}}}
return Ok(Flow::Return(v_out_464.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 1000
fn v_callback_477(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(true))
}
// callback @ 1000
fn v_callback_478(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(B(false))
}
// CorsairBragiHidClient_closeResource @ 998
fn v_CorsairBragiHidClient_closeResource_470(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_471=Cell::new(U);
let v_handle_472=Cell::new(U);
let v_resourceId_473=Cell::new(U);
store(&v_slot_471,arg(args,0));
store(&v_handle_472,arg(args,1));
store(&v_resourceId_473,arg(args,2));
{

{let v_attempt_475=Cell::new(U);store(&v_attempt_475,D(0.0));'v_loop_474: while c.truth(B(c.cmp(v_attempt_475.get(),c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"RESOURCE_CLOSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_474_next: {{
let v_closed_476=Cell::new(U);
store(&v_closed_476,c.wait(c.method(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("closeHandle"),&[v_slot_471.get(),v_handle_472.get(),c.get(this,S("packetSize"))?])?,v_resourceId_473.get(),S("acknowledge")])?,S("then"),&[c.func(v_callback_477,false,Some(this),&[]),c.func(v_callback_478,false,Some(this),&[])])?)?);
if c.truth(v_closed_476.get()){return Ok(B(true));}
}}let _={let old=v_attempt_475.get();let new=c.add(old,D(1.0));store(&v_attempt_475,new);new};}}
return Ok(B(false));
}
Ok(U)
}
// CorsairBragiHidClient_requireWritable @ 1006
fn v_CorsairBragiHidClient_requireWritable_479(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_capability_480=Cell::new(U);
let v_label_481=Cell::new(U);
store(&v_capability_480,arg(args,0));
store(&v_label_481,arg(args,1));
{
let v_mouse_482=Cell::new(U);
store(&v_mouse_482,{let left={let left=c.get(this,S("lastMouse"))?;if left.nil(){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}};if left.nil(){Null}else{left}});
if c.truth({let left=B(!c.truth(v_mouse_482.get()));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("writesFor"),&[v_mouse_482.get()])?,S("includes"),&[v_capability_480.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Corsair mouse does not support changing "),v_label_481.get(),S(" yet.")])])?);
}}
if c.truth({let left=B(c.eq(c.get(this,S("lastMode"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?));if c.truth(left){B(!c.truth(c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[c.get(this,S("lastSlot"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.method(this,S("softwareModeMessage"),&[c.get(this,S("lastSlot"))?])?])?);
}}
return Ok(c.obj(&[(S("slot"),c.get(this,S("lastSlot"))?),
(S("mouse"),v_mouse_482.get())]));
}
Ok(U)
}
// CorsairBragiHidClient_writesFor @ 1018
fn v_CorsairBragiHidClient_writesFor_483(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mouse_484=Cell::new(U);
store(&v_mouse_484,arg(args,0));
{

if c.truth({let left='v_opt_485: {c.get({let optional=v_mouse_484.get();if optional.nil(){break 'v_opt_485 U;}optional},S("writesCableOnly"))?};if c.truth(left){c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RECEIVERS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?}else{left}}){return Ok(c.list(&[]));}
return Ok({let left='v_opt_486: {c.get({let optional=v_mouse_484.get();if optional.nil(){break 'v_opt_486 U;}optional},S("verifiedWrites"))?};if left.nil(){c.list(&[])}else{left}});
}
Ok(U)
}
// CorsairBragiHidClient_sendWrite @ 1024
fn v_CorsairBragiHidClient_sendWrite_487(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_488=Cell::new(U);
let v_mouse_489=Cell::new(U);
let v_write_490=Cell::new(U);
store(&v_slot_488,arg(args,0));
store(&v_mouse_489,arg(args,1));
store(&v_write_490,arg(args,2));
{

if c.truth(B(!c.truth(c.get(v_mouse_489.get(),S("writesNeedSoftwareMode"))?))){return Ok(c.wait(c.call(v_write_490.get(),U,&[])?)?);}
let _=c.wait(c.method(this,S("withSoftwareMode"),&[v_slot_488.get(),v_write_490.get()])?)?;
let _=c.method(this,S("assertReturnedToHardwareMode"),&[v_slot_488.get()])?;
}
Ok(U)
}
// CorsairBragiHidClient_assertReturnedToHardwareMode @ 1031
fn v_CorsairBragiHidClient_assertReturnedToHardwareMode_491(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_492=Cell::new(U);
store(&v_slot_492,arg(args,0));
{

if c.truth(c.method(c.get(this,S("softwareModeOwed"))?,S("has"),&[v_slot_492.get()])?){return Err(c.new_(c.global("Error"),&[c.method(this,S("softwareModeMessage"),&[v_slot_492.get()])?])?);}
}
Ok(U)
}
// CorsairBragiHidClient_ensureHardwareMode @ 1036
fn v_CorsairBragiHidClient_ensureHardwareMode_493(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_494=Cell::new(U);
store(&v_slot_494,arg(args,0));
{
let v_mode_495=Cell::new(U);
store(&v_mode_495,c.wait(c.method(this,S("reconcileOwedMode"),&[v_slot_494.get(),c.wait(c.method(this,S("value"),&[v_slot_494.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?])?)?])?)?);
if c.truth(B(!c.eq(v_mode_495.get(),Null))){let _={let obj=this;let key=S("lastMode");c.set(obj,key,v_mode_495.get())?};}
if c.truth(B(c.eq(v_mode_495.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("software"))?))){{

return Err(c.new_(c.global("Error"),&[c.method(this,S("softwareModeMessage"),&[v_slot_494.get()])?])?);
}}
if c.truth(B(!c.eq(v_mode_495.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MODE")?,S("hardware"))?))){{

return Err(c.new_(c.global("Error"),&[S("Could not confirm the Corsair mouse is in hardware mode before writing.")])?);
}}
}
Ok(U)
}
// callback @ 1049
fn v_callback_499(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_500=Cell::new(U);
store(&v_reply_500,arg(args,0));
Ok(c.get(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[v_reply_500.get()])?,S("value"))?)
}
// callback @ 1049
fn v_callback_501(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// CorsairBragiHidClient_value @ 1048
fn v_CorsairBragiHidClient_value_496(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_497=Cell::new(U);
let v_property_498=Cell::new(U);
store(&v_slot_497,arg(args,0));
store(&v_property_498,arg(args,1));
{

return Ok(c.wait(c.method(c.method(this,S("get"),&[v_slot_497.get(),v_property_498.get()])?,S("then"),&[c.func(v_callback_499,false,Some(this),&[]),c.func(v_callback_501,false,Some(this),&[])])?)?);
}
Ok(U)
}
// CorsairBragiHidClient_get @ 1052
fn v_CorsairBragiHidClient_get_502(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_503=Cell::new(U);
let v_property_504=Cell::new(U);
store(&v_slot_503,arg(args,0));
store(&v_property_504,arg(args,1));
{

return Ok(c.wait(c.method(this,S("exchange"),&[c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiEncode")?,S("get"),&[v_slot_503.get(),v_property_504.get(),c.get(this,S("packetSize"))?])?,v_property_504.get(),S("answer")])?)?);
}
Ok(U)
}
// CorsairBragiHidClient_set @ 1056
fn v_CorsairBragiHidClient_set_505(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_506=Cell::new(U);
let v_property_507=Cell::new(U);
store(&v_request_506,arg(args,0));
store(&v_property_507,arg(args,1));
{

let _=c.wait(c.method(this,S("exchange"),&[v_request_506.get(),v_property_507.get(),S("acknowledge")])?)?;
}
Ok(U)
}
// callback @ 1064
fn v_callback_515(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_509=caps[0];
let v_candidate_516=Cell::new(U);
store(&v_candidate_516,arg(args,0));
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiIsReplyTo")?,U,&[c.val(v_request_509),v_candidate_516.get()])?)
}
// CorsairBragiHidClient_exchange @ 1059
fn v_CorsairBragiHidClient_exchange_508(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_509=c.slot(U);
let v_property_510=Cell::new(U);
let v_verb_511=Cell::new(U);
c.assign(v_request_509,arg(args,0));
store(&v_property_510,arg(args,1));
store(&v_verb_511,arg(args,2));
{
let v_deadline_512=Cell::new(U);
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[D(0.0),c.get(c.val(v_request_509),S("buffer"))?])?)?;
store(&v_deadline_512,c.add(c.method(c.global("Date"),S("now"),&[])?,c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"REPLY_TIMEOUT_MS")?));
{'v_loop_513: while c.truth(B(c.cmp(c.method(c.global("Date"),S("now"),&[])?,v_deadline_512.get())<0.0)){c.step()?;'v_loop_513_next: {{
let v_reply_514=Cell::new(U);
store(&v_reply_514,c.method(c.get(this,S("inbox"))?,S("find"),&[c.func(v_callback_515,false,Some(this),&[v_request_509])])?);
if c.truth(v_reply_514.get()){{
let v_status_517=Cell::new(U);
let v_v_518=c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiDecode")?,S("reply"),&[v_reply_514.get()])?;store(&v_status_517,c.get(v_v_518,S("status"))?);
if c.truth(B(!c.eq(v_status_517.get(),D(0.0)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair property 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[v_property_510.get(),D(2.0)])?,S(": "),c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiStatusText")?,U,&[v_status_517.get()])?,S(".")])])?);}
return Ok(v_reply_514.get());
}}
let _=c.wait(c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"delay")?,U,&[c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"REPLY_POLL_MS")?])?)?;
}}}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Corsair mouse did not "),v_verb_511.get(),S(" property 0x"),c.call(c.load("m_drivers_corsair_bragi_hid",super::m_drivers_corsair_bragi_hid::init,"hex")?,U,&[v_property_510.get(),D(2.0)])?,S(".")])])?);
}
Ok(U)
}
// callback @ 1077
fn v_callback_522(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 1077
fn v_callback_523(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// CorsairBragiHidClient_run @ 1075
fn v_CorsairBragiHidClient_run_519(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_520=Cell::new(U);
store(&v_operation_520,arg(args,0));
{
let v_result_521=Cell::new(U);
store(&v_result_521,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_520.get(),v_operation_520.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_521.get(),S("then"),&[c.func(v_callback_522,false,Some(this),&[]),c.func(v_callback_523,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_521.get())?);
}
Ok(U)
}
// CorsairBragiHidClient_fields @ 0
fn v_CorsairBragiHidClient_fields_524(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("inbox");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastSlot");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("lastMouse");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastMode");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastBrightness");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastNonZeroBrightness");c.set(obj,key,D(100.0))?};
let _={let obj=this;let key=S("lastStages");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("lastSettingsResourceId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("resourceHandle");c.set(obj,key,c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_GENERIC_HANDLE")?)?};
let _={let obj=this;let key=S("profileHeaderId");c.set(obj,key,U)?};
let _={let obj=this;let key=S("setDpiStageValue");c.set(obj,key,U)?};
let _={let obj=this;let key=S("strictResourceClose");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("profileLayout");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onboardCache");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("softwareModeOwed");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
let _={let obj=this;let key=S("lastLightingLayers");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("lastStaticColor");c.set(obj,key,S("#ffffff"))?};
let _={let obj=this;let key=S("lastSpectrumSpeed");c.set(obj,key,D(2.0))?};
let _={let obj=this;let key=S("lastSideColor");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("lastNonZeroSideColor");c.set(obj,key,S("#ffffff"))?};
let _={let obj=this;let key=S("lastActiveStageColor");c.set(obj,key,S("#ffffff"))?};
let _={let obj=this;let key=S("pendingLightingReload");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("readLighting");c.set(obj,key,B(true))?};
}
Ok(U)
}
