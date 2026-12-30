// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/viper-mini-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_viper_mini_hid","isControlInterface",c.func(v_isControlInterface_1,false,None,&[]));
c.define("m_drivers_razer_viper_mini_hid","viperMiniLightingEffect",c.func(v_viperMiniLightingEffect_8,false,None,&[]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_PRODUCT_ID",D(138.0));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_TRANSACTION_ID",D(255.0));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_KEYMAP_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?);
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_DPI_READ",c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(7.0)),
(S("args"),c.list(&[D(0.0)]))]));
c.define("m_drivers_razer_viper_mini_hid","RATES_WIRED",c.list(&[D(125.0),D(500.0),D(1000.0)]));
c.define("m_drivers_razer_viper_mini_hid","DPI_MIN",D(100.0));
c.define("m_drivers_razer_viper_mini_hid","DPI_MAX",D(8500.0));
c.define("m_drivers_razer_viper_mini_hid","RESPONSE_DELAY_MS",D(100.0));
c.define("m_drivers_razer_viper_mini_hid","RESPONSE_ATTEMPTS",D(6.0));
c.define("m_drivers_razer_viper_mini_hid","SEND_ATTEMPTS",D(3.0));
c.define("m_drivers_razer_viper_mini_hid","PROBE_GAP_MS",D(20.0));
c.define("m_drivers_razer_viper_mini_hid","KEYMAP_POLL_MS",c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_DELAY_MS")?);
c.define("m_drivers_razer_viper_mini_hid","KEYMAP_ATTEMPTS",c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_ATTEMPTS")?);
c.define("m_drivers_razer_viper_mini_hid","PROBE_RETRY_LIMIT",D(2.0));
c.define("m_drivers_razer_viper_mini_hid","KEYMAP_SETTLE_MS",D(60.0));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_LIGHTING_ZONE",S("Logo"));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_EFFECT_MODES",c.list(&[S("Off"),S("Spectrum"),S("Static"),S("Reactive"),S("Breathing random"),S("Breathing single"),S("Breathing dual")]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_COLOR_MODES",c.list(&[S("Static"),S("Reactive"),S("Breathing single"),S("Breathing dual")]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_DUAL_COLOR_MODES",c.list(&[S("Breathing dual")]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_REACTIVE_MODES",c.list(&[S("Reactive")]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_REACTIVE_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0)]));
c.define("m_drivers_razer_viper_mini_hid","VIPER_MINI_EFFECT_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_3F")?);
c.define("m_drivers_razer_viper_mini_hid","RazerViperMiniHidClient",{let class=c.class("RazerViperMiniHidClient",U,c.func(v_RazerViperMiniHidClient_fields_195,false,None,&[]),c.func(v_RazerViperMiniHidClient_constructor_11,false,None,&[]),&[(true,false,"isSupported",c.func(v_RazerViperMiniHidClient_isSupported_13,false,None,&[])),
(false,false,"open",c.func(v_RazerViperMiniHidClient_open_15,true,None,&[])),
(false,false,"close",c.func(v_RazerViperMiniHidClient_close_16,true,None,&[])),
(false,false,"displayName",c.func(v_RazerViperMiniHidClient_displayName_17,false,None,&[])),
(false,false,"isWireless",c.func(v_RazerViperMiniHidClient_isWireless_18,false,None,&[])),
(false,false,"maxDpi",c.func(v_RazerViperMiniHidClient_maxDpi_19,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RazerViperMiniHidClient_getSupportedPollingRates_20,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RazerViperMiniHidClient_getDpiOptions_22,false,None,&[])),
(false,false,"readStatus",c.func(v_RazerViperMiniHidClient_readStatus_26,true,None,&[])),
(false,false,"setDpi",c.func(v_RazerViperMiniHidClient_setDpi_37,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RazerViperMiniHidClient_setPollingRate_45,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_RazerViperMiniHidClient_readButtonMappings_48,true,None,&[])),
(false,false,"readKeymapTable",c.func(v_RazerViperMiniHidClient_readKeymapTable_51,true,None,&[])),
(false,false,"probeButtonMappings",c.func(v_RazerViperMiniHidClient_probeButtonMappings_57,true,None,&[])),
(false,false,"probeOnce",c.func(v_RazerViperMiniHidClient_probeOnce_73,true,None,&[])),
(false,false,"readControlMapping",c.func(v_RazerViperMiniHidClient_readControlMapping_76,true,None,&[])),
(false,false,"currentButtonMappings",c.func(v_RazerViperMiniHidClient_currentButtonMappings_88,true,None,&[])),
(false,false,"readHypershiftMappings",c.func(v_RazerViperMiniHidClient_readHypershiftMappings_104,true,None,&[])),
(false,false,"forgetBeforeWrite",c.func(v_RazerViperMiniHidClient_forgetBeforeWrite_105,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_RazerViperMiniHidClient_setButtonMapping_112,true,None,&[])),
(false,false,"setKeyboardMapping",c.func(v_RazerViperMiniHidClient_setKeyboardMapping_122,true,None,&[])),
(false,false,"setLighting",c.func(v_RazerViperMiniHidClient_setLighting_133,true,None,&[])),
(false,false,"lightingFromCache",c.func(v_RazerViperMiniHidClient_lightingFromCache_140,false,None,&[])),
(false,false,"once",c.func(v_RazerViperMiniHidClient_once_141,false,None,&[])),
(false,false,"request",c.func(v_RazerViperMiniHidClient_request_147,true,None,&[])),
(false,false,"exchange",c.func(v_RazerViperMiniHidClient_exchange_160,true,None,&[])),
(false,false,"awaitReply",c.func(v_RazerViperMiniHidClient_awaitReply_173,true,None,&[])),
(false,false,"isMappingRead",c.func(v_RazerViperMiniHidClient_isMappingRead_187,false,None,&[])),
(false,false,"copyDataView",c.func(v_RazerViperMiniHidClient_copyDataView_189,false,None,&[])),
(false,false,"delay",c.func(v_RazerViperMiniHidClient_delay_191,false,None,&[]))]);class});
Ok(U)
}
// isControlInterface @ 77
fn v_isControlInterface_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{
let v_collection_3=Cell::new(U);
let v_rest_4=Cell::new(U);
let v_v_5=c.get(v_device_2.get(),S("collections"))?;store(&v_collection_3,c.get(v_v_5,D(0.0))?);store(&v_rest_4,c.rest(v_v_5,1)?);
return Ok({let left={let left=B(c.eq(c.get(v_rest_4.get(),S("length"))?,D(0.0)));if c.truth(left){B(c.eq('v_opt_6: {c.get({let optional=v_collection_3.get();if optional.nil(){break 'v_opt_6 U;}optional},S("usagePage"))?},D(1.0)))}else{left}};if c.truth(left){B(c.eq('v_opt_7: {c.get({let optional=v_collection_3.get();if optional.nil(){break 'v_opt_7 U;}optional},S("usage"))?},D(2.0)))}else{left}});
}
Ok(U)
}
// viperMiniLightingEffect @ 86
fn v_viperMiniLightingEffect_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_9=Cell::new(U);
store(&v_lighting_9,arg(args,0));
{

'v_switch_10:{let disc=c.get(v_lighting_9.get(),S("mode"))?;let start=if c.eq(disc,S("Off")){0}else if c.eq(disc,S("Spectrum")){1}else if c.eq(disc,S("Static")){2}else if c.eq(disc,S("Reactive")){3}else if c.eq(disc,S("Breathing random")){4}else if c.eq(disc,S("Breathing single")){5}else if c.eq(disc,S("Breathing dual")){6}else {7};if start<=0 {return Ok(S("off"));}
if start<=1 {return Ok(S("spectrum"));}
if start<=2 {return Ok(S("static"));}
if start<=3 {return Ok(S("reactive"));}
if start<=4 {return Ok(S("breathing-random"));}
if start<=5 {return Ok(S("breathing-single"));}
if start<=6 {return Ok(S("breathing-dual"));}
if start<=7 {return Ok(Null);}}
}
Ok(U)
}
// RazerViperMiniHidClient_constructor @ 131
fn v_RazerViperMiniHidClient_constructor_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_12.get())?};
}
Ok(U)
}
// RazerViperMiniHidClient_isSupported @ 134
fn v_RazerViperMiniHidClient_isSupported_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
store(&v_device_14,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_14.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?));if c.truth(left){B(c.eq(c.get(v_device_14.get(),S("productId"))?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"isControlInterface")?,U,&[v_device_14.get()])?}else{left}});
}
Ok(U)
}
// RazerViperMiniHidClient_open @ 139
fn v_RazerViperMiniHidClient_open_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.call(c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"openRazerDevice")?,U,&[c.get(this,S("device"))?])?)?;
}
Ok(U)
}
// RazerViperMiniHidClient_close @ 147
fn v_RazerViperMiniHidClient_close_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("hypershiftMappings");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RazerViperMiniHidClient_displayName @ 155
fn v_RazerViperMiniHidClient_displayName_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Razer Viper Mini")}else{left}});
}
Ok(U)
}
// RazerViperMiniHidClient_isWireless @ 158
fn v_RazerViperMiniHidClient_isWireless_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// RazerViperMiniHidClient_maxDpi @ 161
fn v_RazerViperMiniHidClient_maxDpi_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"DPI_MAX")?);
}
Ok(U)
}
// RazerViperMiniHidClient_getSupportedPollingRates @ 164
fn v_RazerViperMiniHidClient_getSupportedPollingRates_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RATES_WIRED")?)?);v_v_21}));
}
Ok(U)
}
// RazerViperMiniHidClient_getDpiOptions @ 168
fn v_RazerViperMiniHidClient_getDpiOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_23=Cell::new(U);
store(&v_options_23,c.list(&[]));
{let v_dpi_25=Cell::new(U);store(&v_dpi_25,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"DPI_MIN")?);'v_loop_24: while c.truth(B(c.cmp(v_dpi_25.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)){c.step()?;'v_loop_24_next: {let _=c.method(v_options_23.get(),S("push"),&[v_dpi_25.get()])?;}let _={let old=v_dpi_25.get();let new=c.add(old,D(1.0));store(&v_dpi_25,new);new};}}
return Ok(v_options_23.get());
}
Ok(U)
}
// callback @ 176
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("firmware"))?])?)
}
// callback @ 179
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 179
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_35,false,Some(this),&[])])?)
}
// RazerViperMiniHidClient_readStatus @ 174
fn v_RazerViperMiniHidClient_readStatus_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_27=Cell::new(U);
let v_serial_28=Cell::new(U);
let v_dpi_29=Cell::new(U);
let v_pollingRateHz_30=Cell::new(U);
let v_buttonMappings_31=Cell::new(U);
let v_hypershiftMappings_32=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_27,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_33,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_27.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_serial_28,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_34,false,Some(this),&[])])?)?);
store(&v_dpi_29,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_DPI_READ")?])?)?])?);
store(&v_pollingRateHz_30,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
store(&v_buttonMappings_31,c.wait(c.method(this,S("currentButtonMappings"),&[])?)?);
store(&v_hypershiftMappings_32,c.get(this,S("hypershiftMappings"))?);
return Ok(c.obj(&[(S("brand"),S("Razer")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.literal("{\"family\":\"razer\",\"settingsReady\":true,\"valuesVerified\":true,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"defaultDisplayName\":\"Viper Mini\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(v_dpi_29.get(),S("x"))?),
(S("dpiY"),c.get(v_dpi_29.get(),S("y"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),v_pollingRateHz_30.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("Wired USB")),
(S("unitId"),{if c.truth(v_serial_28.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSerial")?,U,&[v_serial_28.get()])?}else{Null}}),
(S("razerButtonMappings"),{let left=v_buttonMappings_31.get();if left.nil(){U}else{left}}),
(S("razerHypershiftMappings"),{let left=v_hypershiftMappings_32.get();if left.nil(){U}else{left}}),
(S("razerHypershiftWritable"),B(true)),
(S("razerButtonOptions"),c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.load("m_razer_codec",super::m_razer_codec::init,"VIPER_MINI_BUTTON_MAPPINGS")?)?);v_v_36})),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[])),
(S("lighting"),c.method(this,S("lightingFromCache"),&[])?),
(S("firmware"),c.list(&[c.concat(&[S("Mouse "),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeFirmwareVersion")?,U,&[v_firmware_27.get()])?,S("")])]))]));
}
Ok(U)
}
// RazerViperMiniHidClient_setDpi @ 221
fn v_RazerViperMiniHidClient_setDpi_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_38=Cell::new(U);
let v_dpiY_39=Cell::new(U);
store(&v_dpi_38,arg(args,0));
let v_v_40=arg(args,1);store(&v_dpiY_39,if v_v_40.undef(){v_dpi_38.get()}else{v_v_40});
{
let v_ceiling_41=Cell::new(U);
let v_confirmed_42=Cell::new(U);
store(&v_ceiling_41,c.method(this,S("maxDpi"),&[])?);
{'v_loop_43: for elem in c.items(c.list(&[v_dpi_38.get(),v_dpiY_39.get()]))?{c.step()?;let v_value_44=Cell::new(U);store(&v_value_44,elem);'v_loop_43_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_44.get()])?));if !c.truth(left){B(c.cmp(v_value_44.get(),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_44.get(),v_ceiling_41.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"DPI_MIN")?,S(" and "),c.method(v_ceiling_41.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}}}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiCommand")?,U,&[v_dpi_38.get(),v_dpiY_39.get()])?])?)?;
store(&v_confirmed_42,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_DPI_READ")?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_42.get(),S("x"))?,v_dpi_38.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_42.get(),S("y"))?,v_dpiY_39.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_42.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_38.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_42.get(),S("x"))?);
}
Ok(U)
}
// RazerViperMiniHidClient_setPollingRate @ 235
fn v_RazerViperMiniHidClient_setPollingRate_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_46=Cell::new(U);
store(&v_pollingRateHz_46,arg(args,0));
{
let v_confirmed_47=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_46.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.method(v_pollingRateHz_46.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLegacyPollingCommand")?,U,&[v_pollingRateHz_46.get()])?])?)?;
store(&v_confirmed_47,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_47.get(),v_pollingRateHz_46.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmed_47.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(v_pollingRateHz_46.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(v_confirmed_47.get());
}
Ok(U)
}
// RazerViperMiniHidClient_readButtonMappings @ 255
fn v_RazerViperMiniHidClient_readButtonMappings_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_49=Cell::new(U);
let v_v_50=arg(args,0);store(&v_layer_49,if v_v_50.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_50});
{

return Ok(c.get(c.wait(c.method(this,S("probeButtonMappings"),&[v_layer_49.get()])?)?,S("mappings"))?);
}
Ok(U)
}
// callback @ 265
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 265
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_layer_52=caps[0];
let v_packet_56=Cell::new(U);
store(&v_packet_56,arg(args,0));
Ok({let left=B(c.eq(c.get(v_packet_56.get(),D(8.0))?,c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?));if c.truth(left){B(c.eq(c.get(v_packet_56.get(),D(10.0))?,c.val(v_layer_52)))}else{left}})
}
// RazerViperMiniHidClient_readKeymapTable @ 262
fn v_RazerViperMiniHidClient_readKeymapTable_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_52=c.slot(U);
c.assign(v_layer_52,arg(args,0));
{
let v_reply_53=Cell::new(U);
store(&v_reply_53,c.wait(c.method(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadKeymapTableCommand")?,U,&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?,c.val(v_layer_52)])?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_KEYMAP_TRANSACTION_ID")?,B(false),c.func(v_callback_55,false,Some(this),&[v_layer_52])])?,S("catch"),&[c.func(v_callback_54,false,Some(this),&[])])?)?);
return Ok({if c.truth(v_reply_53.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeKeymapTable")?,U,&[v_reply_53.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STORAGE")?,c.val(v_layer_52)])?}else{Null}});
}
Ok(U)
}
// RazerViperMiniHidClient_probeButtonMappings @ 277
fn v_RazerViperMiniHidClient_probeButtonMappings_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_58=Cell::new(U);
store(&v_layer_58,arg(args,0));
{
let v_table_59=Cell::new(U);
let v_mappings_60=Cell::new(U);
let v_complete_61=Cell::new(U);
store(&v_table_59,c.wait(c.method(this,S("readKeymapTable"),&[v_layer_58.get()])?)?);
if c.truth(v_table_59.get()){{
let v_mappings_62=Cell::new(U);
let v_complete_63=Cell::new(U);
store(&v_mappings_62,c.obj(&[]));
store(&v_complete_63,B(true));
{'v_loop_64: for elem in c.items(c.load("m_razer_codec",super::m_razer_codec::init,"VIPER_MINI_BUTTON_CONTROLS")?)?{c.step()?;let v_control_65=Cell::new(U);store(&v_control_65,elem);'v_loop_64_next: {{
let v_label_66=Cell::new(U);
store(&v_label_66,c.method(v_table_59.get(),S("get"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerButtonControlIndex")?,U,&[v_control_65.get()])?])?);
if c.truth(v_label_66.get()){let _={let obj=v_mappings_62.get();let key=v_control_65.get();c.set(obj,key,v_label_66.get())?};}else{let _={store(&v_complete_63,B(false))};}
}}}}
if c.truth({let left=v_complete_63.get();if !c.truth(left){B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[v_mappings_62.get()])?,S("length"))?,D(0.0))>0.0)}else{left}}){return Ok(c.obj(&[(S("mappings"),v_mappings_62.get()),
(S("complete"),v_complete_63.get())]));}
}}
store(&v_mappings_60,c.obj(&[]));
store(&v_complete_61,B(true));
{'v_loop_67: for elem in c.items(c.load("m_razer_codec",super::m_razer_codec::init,"VIPER_MINI_BUTTON_CONTROLS")?)?{c.step()?;let v_control_68=Cell::new(U);store(&v_control_68,elem);'v_loop_67_next: {{
let v_reply_69=Cell::new(U);
let v_mapping_70=Cell::new(U);
store(&v_reply_69,c.wait(c.method(this,S("readControlMapping"),&[v_control_68.get(),v_layer_58.get()])?)?);
store(&v_mapping_70,{if c.truth(v_reply_69.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_reply_69.get()])?}else{Null}});
if c.truth(v_mapping_70.get()){{

let _={let obj=v_mappings_60.get();let key=v_control_68.get();c.set(obj,key,v_mapping_70.get())?};
}}else{{
let v_key_71=Cell::new(U);
store(&v_key_71,{if c.truth(v_reply_69.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeKeyboardMapping")?,U,&[v_reply_69.get()])?}else{Null}});
if c.truth(v_key_71.get()){{

let _={let obj=v_mappings_60.get();let key=v_control_68.get();c.set(obj,key,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_key_71.get()])?)?};
}}else{{
let v_dpi_72=Cell::new(U);
store(&v_dpi_72,{if c.truth(v_reply_69.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeDpiAction")?,U,&[v_reply_69.get()])?}else{Null}});
if c.truth(v_dpi_72.get()){let _={let obj=v_mappings_60.get();let key=v_control_68.get();c.set(obj,key,v_dpi_72.get())?};}else{let _={store(&v_complete_61,B(false))};}
}}
}}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"PROBE_GAP_MS")?])?)?;
}}}}
return Ok(c.obj(&[(S("mappings"),{if c.truth(B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[v_mappings_60.get()])?,S("length"))?,D(0.0))>0.0)){v_mappings_60.get()}else{Null}}),
(S("complete"),v_complete_61.get())]));
}
Ok(U)
}
// callback @ 328
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("probing");c.set(obj,key,Null)?};
}
Ok(U)
}
// RazerViperMiniHidClient_probeOnce @ 326
fn v_RazerViperMiniHidClient_probeOnce_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_probe_74=Cell::new(U);
store(&v_probe_74,arg(args,0));
{

if c.truth(B(!c.truth(c.get(this,S("probing"))?))){{

let _={let obj=this;let key=S("probing");c.set(obj,key,c.method(c.call(v_probe_74.get(),U,&[])?,S("finally"),&[c.func(v_callback_75,false,Some(this),&[])])?)?};
}}
let _=c.wait(c.get(this,S("probing"))?)?;
}
Ok(U)
}
// callback @ 347
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expected_80=caps[0];
let v_packet_85=Cell::new(U);
store(&v_packet_85,arg(args,0));
Ok(B(c.eq(c.get(v_packet_85.get(),D(9.0))?,c.val(v_expected_80))))
}
// callback @ 348
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 353
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// RazerViperMiniHidClient_readControlMapping @ 341
fn v_RazerViperMiniHidClient_readControlMapping_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_77=Cell::new(U);
let v_layer_78=Cell::new(U);
store(&v_control_77,arg(args,0));
store(&v_layer_78,arg(args,1));
{
let v_command_79=Cell::new(U);
let v_expected_80=c.slot(U);
let v_accept_81=Cell::new(U);
let v_fast_82=Cell::new(U);
store(&v_command_79,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerReadButtonMappingCommand")?,U,&[v_control_77.get(),v_layer_78.get()])?);
c.assign(v_expected_80,'v_opt_83: {c.get({let optional=c.get(v_command_79.get(),S("args"))?;if optional.nil(){break 'v_opt_83 U;}optional},D(1.0))?});
store(&v_accept_81,{if c.truth(B(c.eq(c.val(v_expected_80),U))){U}else{c.func(v_callback_84,false,Some(this),&[v_expected_80])}});
store(&v_fast_82,c.wait(c.method(c.method(this,S("request"),&[v_command_79.get(),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_KEYMAP_TRANSACTION_ID")?,B(false),v_accept_81.get(),c.obj(&[(S("delay"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"KEYMAP_POLL_MS")?),
(S("attempts"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"KEYMAP_ATTEMPTS")?)])])?,S("catch"),&[c.func(v_callback_86,false,Some(this),&[])])?)?);
if c.truth(v_fast_82.get()){return Ok(v_fast_82.get());}
return Ok(c.wait(c.method(c.method(this,S("request"),&[v_command_79.get(),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_KEYMAP_TRANSACTION_ID")?,B(false),v_accept_81.get()])?,S("catch"),&[c.func(v_callback_87,false,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 364
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_mappings_91=Cell::new(U);
let v_complete_92=Cell::new(U);
let v_v_93=c.wait(c.method(this,S("probeButtonMappings"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?])?)?;store(&v_mappings_91,c.get(v_v_93,S("mappings"))?);store(&v_complete_92,c.get(v_v_93,S("complete"))?);
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let left=v_mappings_91.get();if left.nil(){c.get(this,S("buttonMappings"))?}else{left}})?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,{let left=v_complete_92.get();if !c.truth(left){B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[{let left=v_mappings_91.get();if left.nil(){c.obj(&[])}else{left}}])?,S("length"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"VIPER_MINI_BUTTON_CONTROLS")?,S("length"))?)>=0.0)}else{left}})?};
}
Ok(U)
}
// callback @ 372
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_95=Cell::new(U);
store(&v_control_95,arg(args,0));
Ok(B(c.eq('v_opt_96: {c.get({let optional=c.get(this,S("buttonMappings"))?;if optional.nil(){break 'v_opt_96 U;}optional},v_control_95.get())?},U)))
}
// RazerViperMiniHidClient_currentButtonMappings @ 362
fn v_RazerViperMiniHidClient_currentButtonMappings_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_missing_89=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("buttonMappingsKnown"))?))){{

let _=c.wait(c.method(this,S("probeOnce"),&[c.func(v_callback_90,true,Some(this),&[])])?)?;
return Ok(c.get(this,S("buttonMappings"))?);
}}
store(&v_missing_89,c.method(c.load("m_razer_codec",super::m_razer_codec::init,"VIPER_MINI_BUTTON_CONTROLS")?,S("filter"),&[c.func(v_callback_94,false,Some(this),&[])])?);
if c.truth(B(c.eq(c.get(v_missing_89.get(),S("length"))?,D(0.0)))){return Ok(c.get(this,S("buttonMappings"))?);}
{'v_loop_97: for elem in c.items(c.method(v_missing_89.get(),S("slice"),&[D(0.0),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"PROBE_RETRY_LIMIT")?])?)?{c.step()?;let v_control_98=Cell::new(U);store(&v_control_98,elem);'v_loop_97_next: {{
let v_reply_99=Cell::new(U);
let v_mapping_100=Cell::new(U);
let v_key_101=Cell::new(U);
store(&v_reply_99,c.wait(c.method(this,S("readControlMapping"),&[v_control_98.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?])?)?);
if c.truth(B(!c.truth(v_reply_99.get()))){break 'v_loop_97_next;}
store(&v_mapping_100,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_reply_99.get()])?);
store(&v_key_101,{if c.truth(v_mapping_100.get()){Null}else{c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeKeyboardMapping")?,U,&[v_reply_99.get()])?}});
if c.truth(v_mapping_100.get()){let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_102=c.obj(&[]);c.copy(v_obj_102,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_102,v_control_98.get(),v_mapping_100.get())?;v_obj_102})?};}else{if c.truth(v_key_101.get()){let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_103=c.obj(&[]);c.copy(v_obj_103,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_103,v_control_98.get(),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_key_101.get()])?)?;v_obj_103})?};}}
}}}}
return Ok(c.get(this,S("buttonMappings"))?);
}
Ok(U)
}
// RazerViperMiniHidClient_readHypershiftMappings @ 399
fn v_RazerViperMiniHidClient_readHypershiftMappings_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("hypershiftMappings"))?);
}
Ok(U)
}
// RazerViperMiniHidClient_forgetBeforeWrite @ 402
fn v_RazerViperMiniHidClient_forgetBeforeWrite_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_106=Cell::new(U);
let v_layer_107=Cell::new(U);
store(&v_control_106,arg(args,0));
store(&v_layer_107,arg(args,1));
{
let v_known_108=Cell::new(U);
store(&v_known_108,c.get(this,S("buttonMappingsKnown"))?);
if c.truth(B(c.eq(v_layer_107.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?))){{

let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(false))?};
}}else{if c.truth(c.get(this,S("hypershiftMappings"))?){{
let v__dropped_109=Cell::new(U);
let v_rest_110=Cell::new(U);
let v_v_111=c.get(this,S("hypershiftMappings"))?;store(&v__dropped_109,c.get(v_v_111,v_control_106.get())?);store(&v_rest_110,c.except(v_v_111,&[v_control_106.get()])?);
let _={let obj=this;let key=S("hypershiftMappings");c.set(obj,key,{if c.truth(B(c.cmp(c.get(c.method(c.global("Object"),S("keys"),&[v_rest_110.get()])?,S("length"))?,D(0.0))>0.0)){v_rest_110.get()}else{Null}})?};
}}}
return Ok(v_known_108.get());
}
Ok(U)
}
// RazerViperMiniHidClient_setButtonMapping @ 419
fn v_RazerViperMiniHidClient_setButtonMapping_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_113=Cell::new(U);
let v_mapping_114=Cell::new(U);
let v_layer_115=Cell::new(U);
store(&v_control_113,arg(args,0));
store(&v_mapping_114,arg(args,1));
let v_v_116=arg(args,2);store(&v_layer_115,if v_v_116.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_116});
{
let v_known_117=Cell::new(U);
let v_reply_118=Cell::new(U);
let v_confirmed_119=Cell::new(U);
store(&v_known_117,c.method(this,S("forgetBeforeWrite"),&[v_control_113.get(),v_layer_115.get()])?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetButtonMappingCommand")?,U,&[v_control_113.get(),v_mapping_114.get(),v_layer_115.get()])?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_KEYMAP_TRANSACTION_ID")?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"KEYMAP_SETTLE_MS")?])?)?;
store(&v_reply_118,c.wait(c.method(this,S("readControlMapping"),&[v_control_113.get(),v_layer_115.get()])?)?);
store(&v_confirmed_119,{if c.truth(v_reply_118.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeButtonMapping")?,U,&[v_reply_118.get()])?}else{Null}});
if c.truth(B(!c.eq(v_confirmed_119.get(),v_mapping_114.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_119.get();if left.nil(){S("an unrecognised mapping")}else{left}},S(" for "),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_113.get())?,S(" instead of "),v_mapping_114.get(),S(".")])])?);
}}
if c.truth({let left=v_known_117.get();if c.truth(left){B(c.eq(v_layer_115.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?))}else{left}}){{

let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_120=c.obj(&[]);c.copy(v_obj_120,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_120,v_control_113.get(),v_confirmed_119.get())?;v_obj_120})?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(true))?};
}}
if c.truth(B(c.eq(v_layer_115.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?))){{

let _={let obj=this;let key=S("hypershiftMappings");c.set(obj,key,{let v_obj_121=c.obj(&[]);c.copy(v_obj_121,c.get(this,S("hypershiftMappings"))?)?;
c.set(v_obj_121,v_control_113.get(),v_confirmed_119.get())?;v_obj_121})?};
}}
return Ok(v_confirmed_119.get());
}
Ok(U)
}
// RazerViperMiniHidClient_setKeyboardMapping @ 446
fn v_RazerViperMiniHidClient_setKeyboardMapping_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_123=Cell::new(U);
let v_key_124=Cell::new(U);
let v_layer_125=Cell::new(U);
store(&v_control_123,arg(args,0));
store(&v_key_124,arg(args,1));
let v_v_126=arg(args,2);store(&v_layer_125,if v_v_126.undef(){c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?}else{v_v_126});
{
let v_known_127=Cell::new(U);
let v_reply_128=Cell::new(U);
let v_confirmed_129=Cell::new(U);
let v_label_130=Cell::new(U);
store(&v_known_127,c.method(this,S("forgetBeforeWrite"),&[v_control_123.get(),v_layer_125.get()])?);
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetKeyboardMappingCommand")?,U,&[v_control_123.get(),v_key_124.get(),v_layer_125.get()])?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_KEYMAP_TRANSACTION_ID")?])?)?;
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"KEYMAP_SETTLE_MS")?])?)?;
store(&v_reply_128,c.wait(c.method(this,S("readControlMapping"),&[v_control_123.get(),v_layer_125.get()])?)?);
store(&v_confirmed_129,{if c.truth(v_reply_128.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerDecodeKeyboardMapping")?,U,&[v_reply_128.get()])?}else{Null}});
store(&v_label_130,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_key_124.get()])?);
if c.truth({let left={let left=B(!c.truth(v_confirmed_129.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_129.get(),S("mods"))?,c.get(v_key_124.get(),S("mods"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_confirmed_129.get(),S("usage"))?,c.get(v_key_124.get(),S("usage"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{if c.truth(v_confirmed_129.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerKeyLabel")?,U,&[v_confirmed_129.get()])?}else{S("a mouse action")}},S(" for "),c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_BUTTON_CONTROL_LABEL")?,v_control_123.get())?,S(" instead of "),v_label_130.get(),S(".")])])?);
}}
if c.truth({let left=v_known_127.get();if c.truth(left){B(c.eq(v_layer_125.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STANDARD_LAYER")?))}else{left}}){{

let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,{let v_obj_131=c.obj(&[]);c.copy(v_obj_131,c.get(this,S("buttonMappings"))?)?;
c.set(v_obj_131,v_control_123.get(),v_label_130.get())?;v_obj_131})?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(true))?};
}}
if c.truth(B(c.eq(v_layer_125.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_HYPERSHIFT_LAYER")?))){{

let _={let obj=this;let key=S("hypershiftMappings");c.set(obj,key,{let v_obj_132=c.obj(&[]);c.copy(v_obj_132,c.get(this,S("hypershiftMappings"))?)?;
c.set(v_obj_132,v_control_123.get(),v_label_130.get())?;v_obj_132})?};
}}
return Ok(v_label_130.get());
}
Ok(U)
}
// callback @ 478
fn v_callback_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_134=caps[0];
let v_speed_138=Cell::new(U);
store(&v_speed_138,arg(args,0));
Ok(B(c.eq(v_speed_138.get(),c.get(c.val(v_lighting_134),S("speed"))?)))
}
// RazerViperMiniHidClient_setLighting @ 470
fn v_RazerViperMiniHidClient_setLighting_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_134=c.slot(U);
c.assign(v_lighting_134,arg(args,0));
{
let v_effect_135=Cell::new(U);
let v_options_136=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.val(v_lighting_134),S("zone"))?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_LIGHTING_ZONE")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(c.val(v_lighting_134),S("zone"))?,S("\" lighting zone.")])])?);
}}
store(&v_effect_135,c.call(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"viperMiniLightingEffect")?,U,&[c.val(v_lighting_134)])?);
if c.truth(B(!c.truth(v_effect_135.get()))){return Err(c.new_(c.global("Error"),&[S("Pick an effect first.")])?);}
if c.truth({let left=B(!c.eq(c.get(c.val(v_lighting_134),S("speed"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_REACTIVE_SPEEDS")?,S("some"),&[c.func(v_callback_137,false,Some(this),&[v_lighting_134])])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown reactive speed "),c.get(c.val(v_lighting_134),S("speed"))?,S(".")])])?);
}}
store(&v_options_136,c.obj(&[]));
if c.truth(B(!c.eq(c.get(c.val(v_lighting_134),S("color"))?,Null))){let _={let obj=v_options_136.get();let key=S("color");c.set(obj,key,c.get(c.val(v_lighting_134),S("color"))?)?};}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_134),S("color2"))?,Null))){let _={let obj=v_options_136.get();let key=S("color2");c.set(obj,key,c.get(c.val(v_lighting_134),S("color2"))?)?};}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_134),S("speed"))?,Null))){let _={let obj=v_options_136.get();let key=S("speed");c.set(obj,key,c.get(c.val(v_lighting_134),S("speed"))?)?};}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedEffectCommand")?,U,&[v_effect_135.get(),v_options_136.get()])?,c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_EFFECT_TRANSACTION_ID")?,B(true)])?)?;
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_139=c.obj(&[]);c.copy(v_obj_139,c.val(v_lighting_134))?;v_obj_139})?};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// RazerViperMiniHidClient_lightingFromCache @ 492
fn v_RazerViperMiniHidClient_lightingFromCache_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lighting");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.obj(&[(S("zone"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_LIGHTING_ZONE")?),
(S("modes"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_EFFECT_MODES")?),
(S("mode"),Null),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_COLOR_MODES")?),
(S("dualColorModes"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_DUAL_COLOR_MODES")?),
(S("reactiveModes"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_REACTIVE_MODES")?),
(S("speeds"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_REACTIVE_SPEEDS")?),
(S("speed"),Null),
(S("writeOnly"),B(true))])}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// callback @ 514
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_142=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_142)])?)
}
// RazerViperMiniHidClient_once @ 508
fn v_RazerViperMiniHidClient_once_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_142=c.slot(U);
let v_read_143=Cell::new(U);
c.assign(v_key_142,arg(args,0));
store(&v_read_143,arg(args,1));
{
let v_pending_144=Cell::new(U);
let v_started_145=Cell::new(U);
store(&v_pending_144,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_142)])?);
if c.truth(v_pending_144.get()){return Ok(v_pending_144.get());}
store(&v_started_145,c.call(v_read_143.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_142),v_started_145.get()])?;
let _=c.method(v_started_145.get(),S("catch"),&[c.func(v_callback_146,false,Some(this),&[v_key_142])])?;
return Ok(v_started_145.get());
}
Ok(U)
}
// callback @ 520
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_148=caps[0];
let v_transactionId_149=caps[1];
let v_requireAck_150=caps[2];
let v_accept_151=caps[3];
let v_timing_152=caps[4];


Ok(c.method(this,S("exchange"),&[c.val(v_command_148),c.val(v_transactionId_149),c.val(v_requireAck_150),c.val(v_accept_151),c.val(v_timing_152)])?)
}
// callback @ 520
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_148=caps[0];
let v_transactionId_149=caps[1];
let v_requireAck_150=caps[2];
let v_accept_151=caps[3];
let v_timing_152=caps[4];


Ok(c.method(this,S("exchange"),&[c.val(v_command_148),c.val(v_transactionId_149),c.val(v_requireAck_150),c.val(v_accept_151),c.val(v_timing_152)])?)
}
// callback @ 521
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerViperMiniHidClient_request @ 517
fn v_RazerViperMiniHidClient_request_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_148=c.slot(U);
let v_transactionId_149=c.slot(U);
let v_requireAck_150=c.slot(U);
let v_accept_151=c.slot(U);
let v_timing_152=c.slot(U);
c.assign(v_command_148,arg(args,0));
let v_v_153=arg(args,1);c.assign(v_transactionId_149,if v_v_153.undef(){c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"VIPER_MINI_TRANSACTION_ID")?}else{v_v_153});
let v_v_154=arg(args,2);c.assign(v_requireAck_150,if v_v_154.undef(){B(false)}else{v_v_154});
c.assign(v_accept_151,arg(args,3));
let v_v_155=arg(args,4);c.assign(v_timing_152,if v_v_155.undef(){c.obj(&[(S("delay"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_DELAY_MS")?),
(S("attempts"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_ATTEMPTS")?)])}else{v_v_155});
{
let v_run_156=Cell::new(U);
store(&v_run_156,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_157,false,Some(this),&[v_command_148,v_transactionId_149,v_requireAck_150,v_accept_151,v_timing_152]),c.func(v_callback_158,false,Some(this),&[v_command_148,v_transactionId_149,v_requireAck_150,v_accept_151,v_timing_152])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_156.get(),S("catch"),&[c.func(v_callback_159,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_156.get())?);
}
Ok(U)
}
// RazerViperMiniHidClient_exchange @ 535
fn v_RazerViperMiniHidClient_exchange_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_161=Cell::new(U);
let v_transactionId_162=Cell::new(U);
let v_requireAck_163=Cell::new(U);
let v_accept_164=Cell::new(U);
let v_timing_165=Cell::new(U);
store(&v_command_161,arg(args,0));
store(&v_transactionId_162,arg(args,1));
store(&v_requireAck_163,arg(args,2));
store(&v_accept_164,arg(args,3));
let v_v_166=arg(args,4);store(&v_timing_165,if v_v_166.undef(){c.obj(&[(S("delay"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_DELAY_MS")?),
(S("attempts"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_ATTEMPTS")?)])}else{v_v_166});
{
let v_request_167=Cell::new(U);
let v_getter_168=Cell::new(U);
let v_sends_169=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_request_167,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"encodeRazerRequest")?,U,&[v_command_161.get(),v_transactionId_162.get()])?);
store(&v_getter_168,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"isRazerGetter")?,U,&[v_command_161.get()])?);
store(&v_sends_169,{if c.truth(v_getter_168.get()){c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"SEND_ATTEMPTS")?}else{D(1.0)}});
{let v_attempt_171=Cell::new(U);store(&v_attempt_171,D(0.0));'v_loop_170: while c.truth(B(c.cmp(v_attempt_171.get(),v_sends_169.get())<0.0)){c.step()?;'v_loop_170_next: {{
let v_reply_172=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?,v_request_167.get()])?)?;
store(&v_reply_172,c.wait(c.method(this,S("awaitReply"),&[v_command_161.get(),v_accept_164.get(),v_timing_165.get()])?)?);
if c.truth(v_reply_172.get()){return Ok(v_reply_172.get());}
if c.truth(B(!c.truth(v_getter_168.get()))){{

if c.truth(v_requireAck_163.get()){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the change. Try again.")])?);}
return Ok(c.new_(c.global("Uint8Array"),&[D(0.0)])?);
}}
}}let _={let old=v_attempt_171.get();let new=c.add(old,D(1.0));store(&v_attempt_171,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The mouse kept answering an earlier command — replug it and try again.")])?);
}
Ok(U)
}
// callback @ 578
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_args_181=caps[0];
let v_byte_184=Cell::new(U);
let v_i_185=Cell::new(U);
store(&v_byte_184,arg(args,0));
store(&v_i_185,arg(args,1));
Ok(B(!c.eq(c.get(c.val(v_args_181),v_i_185.get())?,v_byte_184.get())))
}
// RazerViperMiniHidClient_awaitReply @ 565
fn v_RazerViperMiniHidClient_awaitReply_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_174=Cell::new(U);
let v_accept_175=Cell::new(U);
let v_timing_176=Cell::new(U);
store(&v_command_174,arg(args,0));
store(&v_accept_175,arg(args,1));
let v_v_177=arg(args,2);store(&v_timing_176,if v_v_177.undef(){c.obj(&[(S("delay"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_DELAY_MS")?),
(S("attempts"),c.load("m_drivers_razer_viper_mini_hid",super::m_drivers_razer_viper_mini_hid::init,"RESPONSE_ATTEMPTS")?)])}else{v_v_177});
{

{let v_attempt_179=Cell::new(U);store(&v_attempt_179,D(0.0));'v_loop_178: while c.truth(B(c.cmp(v_attempt_179.get(),c.get(v_timing_176.get(),S("attempts"))?)<0.0)){c.step()?;'v_loop_178_next: {{
let v_reply_180=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[c.get(v_timing_176.get(),S("delay"))?])?)?;
store(&v_reply_180,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?])?)?])?);
{let result=match (||->Result<Flow,V>{{
let v_args_181=c.slot(U);
c.assign(v_args_181,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeRazerResponse")?,U,&[v_reply_180.get(),v_command_174.get()])?);
if c.truth({let left=v_accept_175.get();if c.truth(left){B(!c.truth(c.call(v_accept_175.get(),U,&[v_reply_180.get()])?))}else{left}}){return Ok(Flow::Return(Null));}
if c.truth({let left=c.method(this,S("isMappingRead"),&[v_command_174.get()])?;if c.truth(left){'v_opt_182: {{let recv=c.get(v_command_174.get(),S("args"))?;if recv.nil(){break 'v_opt_182 U;}c.method(recv,S("some"),&[c.func(v_callback_183,false,Some(this),&[v_args_181])])?}}}else{left}}){return Ok(Flow::Return(Null));}
return Ok(Flow::Return(c.val(v_args_181)));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_186=Cell::new(U);store(&v_error_186,caught);{

if c.truth(B(!c.truth(B(c.is_a(v_error_186.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?))))){return Err(v_error_186.get());}
if c.truth(B(c.eq(c.get(v_error_186.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("busy"))?))){return Ok(Flow::Continue);}
if c.truth(B(c.eq(c.get(v_error_186.get(),S("status"))?,Null))){return Ok(Flow::Return(Null));}
if c.truth(c.get(v_error_186.get(),S("stale"))?){{

if c.truth(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"isRazerGetter")?,U,&[v_command_174.get()])?){return Ok(Flow::Return(Null));}
return Ok(Flow::Continue);
}}
return Err(v_error_186.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_178;},Flow::Continue=>{break 'v_loop_178_next;}}}
}}let _={let old=v_attempt_179.get();let new=c.add(old,D(1.0));store(&v_attempt_179,new);new};}}
return Ok(Null);
}
Ok(U)
}
// RazerViperMiniHidClient_isMappingRead @ 603
fn v_RazerViperMiniHidClient_isMappingRead_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_188=Cell::new(U);
store(&v_command_188,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_command_188.get(),S("commandClass"))?,c.get(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("buttonMapping"))?,S("commandClass"))?));if c.truth(left){B(c.eq(c.get(v_command_188.get(),S("commandId"))?,c.get(c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("buttonMapping"))?,S("commandId"))?))}else{left}});
}
Ok(U)
}
// RazerViperMiniHidClient_copyDataView @ 606
fn v_RazerViperMiniHidClient_copyDataView_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_190=Cell::new(U);
store(&v_view_190,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_190.get(),S("buffer"))?,S("slice"),&[c.get(v_view_190.get(),S("byteOffset"))?,c.add(c.get(v_view_190.get(),S("byteOffset"))?,c.get(v_view_190.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 610
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_192=caps[0];
let v_resolve_194=Cell::new(U);
store(&v_resolve_194,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_194.get(),c.val(v_milliseconds_192)])?)
}
// RazerViperMiniHidClient_delay @ 609
fn v_RazerViperMiniHidClient_delay_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_192=c.slot(U);
c.assign(v_milliseconds_192,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_193,false,Some(this),&[v_milliseconds_192])])?);
}
Ok(U)
}
// RazerViperMiniHidClient_fields @ 0
fn v_RazerViperMiniHidClient_fields_195(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("lighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttonMappings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("buttonMappingsKnown");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("hypershiftMappings");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("probing");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
