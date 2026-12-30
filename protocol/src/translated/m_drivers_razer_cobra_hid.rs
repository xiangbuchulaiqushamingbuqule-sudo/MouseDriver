// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/cobra-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_cobra_hid","isControlInterface",c.func(v_isControlInterface_1,false,None,&[]));
c.define("m_drivers_razer_cobra_hid","cobraLightingEffect",c.func(v_cobraLightingEffect_12,false,None,&[]));
c.define("m_drivers_razer_cobra_hid","COBRA_PRODUCT_ID",D(163.0));
c.define("m_drivers_razer_cobra_hid","COBRA_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_FF")?);
c.define("m_drivers_razer_cobra_hid","COBRA_DPI_READ",c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(7.0)),
(S("args"),c.list(&[D(0.0)]))]));
c.define("m_drivers_razer_cobra_hid","RATES_WIRED",c.list(&[D(125.0),D(500.0),D(1000.0)]));
c.define("m_drivers_razer_cobra_hid","DPI_MIN",D(100.0));
c.define("m_drivers_razer_cobra_hid","DPI_MAX",D(8500.0));
c.define("m_drivers_razer_cobra_hid","RESPONSE_DELAY_MS",D(100.0));
c.define("m_drivers_razer_cobra_hid","RESPONSE_ATTEMPTS",D(6.0));
c.define("m_drivers_razer_cobra_hid","COBRA_LIGHTING_ZONE",S("Logo"));
c.define("m_drivers_razer_cobra_hid","COBRA_EFFECT_MODES",c.list(&[S("Off"),S("Spectrum"),S("Static"),S("Reactive"),S("Breathing random"),S("Breathing single"),S("Breathing dual")]));
c.define("m_drivers_razer_cobra_hid","COBRA_COLOR_MODES",c.list(&[S("Static"),S("Reactive"),S("Breathing single"),S("Breathing dual")]));
c.define("m_drivers_razer_cobra_hid","COBRA_DUAL_COLOR_MODES",c.list(&[S("Breathing dual")]));
c.define("m_drivers_razer_cobra_hid","COBRA_REACTIVE_MODES",c.list(&[S("Reactive")]));
c.define("m_drivers_razer_cobra_hid","COBRA_REACTIVE_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0)]));
c.define("m_drivers_razer_cobra_hid","COBRA_EFFECT_TRANSACTION_ID",c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?);
c.define("m_drivers_razer_cobra_hid","RazerCobraHidClient",{let class=c.class("RazerCobraHidClient",U,c.func(v_RazerCobraHidClient_fields_84,false,None,&[]),c.func(v_RazerCobraHidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_RazerCobraHidClient_isSupported_17,false,None,&[])),
(false,false,"open",c.func(v_RazerCobraHidClient_open_19,true,None,&[])),
(false,false,"close",c.func(v_RazerCobraHidClient_close_20,true,None,&[])),
(false,false,"displayName",c.func(v_RazerCobraHidClient_displayName_21,false,None,&[])),
(false,false,"isWireless",c.func(v_RazerCobraHidClient_isWireless_22,false,None,&[])),
(false,false,"maxDpi",c.func(v_RazerCobraHidClient_maxDpi_23,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RazerCobraHidClient_getSupportedPollingRates_24,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RazerCobraHidClient_getDpiOptions_26,false,None,&[])),
(false,false,"readStatus",c.func(v_RazerCobraHidClient_readStatus_30,true,None,&[])),
(false,false,"setDpi",c.func(v_RazerCobraHidClient_setDpi_38,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RazerCobraHidClient_setPollingRate_46,true,None,&[])),
(false,false,"setLighting",c.func(v_RazerCobraHidClient_setLighting_49,true,None,&[])),
(false,false,"lightingFromCache",c.func(v_RazerCobraHidClient_lightingFromCache_56,false,None,&[])),
(false,false,"once",c.func(v_RazerCobraHidClient_once_57,false,None,&[])),
(false,false,"request",c.func(v_RazerCobraHidClient_request_63,true,None,&[])),
(false,false,"exchange",c.func(v_RazerCobraHidClient_exchange_71,true,None,&[])),
(false,false,"copyDataView",c.func(v_RazerCobraHidClient_copyDataView_78,false,None,&[])),
(false,false,"delay",c.func(v_RazerCobraHidClient_delay_80,false,None,&[]))]);class});
Ok(U)
}
// callback @ 58
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_9=Cell::new(U);
store(&v_entry_9,arg(args,0));
Ok(B(c.cmp({let left=c.get(v_entry_9.get(),S("usagePage"))?;if left.nil(){D(0.0)}else{left}},D(65280.0))>=0.0))
}
// callback @ 59
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_11=Cell::new(U);
store(&v_entry_11,arg(args,0));
Ok({let left=B(c.eq(c.get(v_entry_11.get(),S("usagePage"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_entry_11.get(),S("usage"))?,D(2.0)))}else{left}})
}
// isControlInterface @ 54
fn v_isControlInterface_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{
let v_collection_3=Cell::new(U);
let v_rest_4=Cell::new(U);
let v_v_5=c.get(v_device_2.get(),S("collections"))?;store(&v_collection_3,c.get(v_v_5,D(0.0))?);store(&v_rest_4,c.rest(v_v_5,1)?);
if c.truth({let left={let left=B(c.eq(c.get(v_rest_4.get(),S("length"))?,D(0.0)));if c.truth(left){B(c.eq('v_opt_6: {c.get({let optional=v_collection_3.get();if optional.nil(){break 'v_opt_6 U;}optional},S("usagePage"))?},D(1.0)))}else{left}};if c.truth(left){B(c.eq('v_opt_7: {c.get({let optional=v_collection_3.get();if optional.nil(){break 'v_opt_7 U;}optional},S("usage"))?},D(2.0)))}else{left}}){return Ok(B(true));}
return Ok({let left=c.method(c.get(v_device_2.get(),S("collections"))?,S("some"),&[c.func(v_callback_8,false,Some(this),&[])])?;if !c.truth(left){c.method(c.get(v_device_2.get(),S("collections"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// cobraLightingEffect @ 66
fn v_cobraLightingEffect_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_13=Cell::new(U);
store(&v_lighting_13,arg(args,0));
{

'v_switch_14:{let disc=c.get(v_lighting_13.get(),S("mode"))?;let start=if c.eq(disc,S("Off")){0}else if c.eq(disc,S("Spectrum")){1}else if c.eq(disc,S("Static")){2}else if c.eq(disc,S("Reactive")){3}else if c.eq(disc,S("Breathing random")){4}else if c.eq(disc,S("Breathing single")){5}else if c.eq(disc,S("Breathing dual")){6}else {7};if start<=0 {return Ok(S("off"));}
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
// RazerCobraHidClient_constructor @ 96
fn v_RazerCobraHidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
}
Ok(U)
}
// RazerCobraHidClient_isSupported @ 99
fn v_RazerCobraHidClient_isSupported_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_18.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?));if c.truth(left){B(c.eq(c.get(v_device_18.get(),S("productId"))?,c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"isControlInterface")?,U,&[v_device_18.get()])?}else{left}});
}
Ok(U)
}
// RazerCobraHidClient_open @ 104
fn v_RazerCobraHidClient_open_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.call(c.load("m_drivers_razer_hid_open",super::m_drivers_razer_hid_open::init,"openRazerDevice")?,U,&[c.get(this,S("device"))?])?)?;
}
Ok(U)
}
// RazerCobraHidClient_close @ 112
fn v_RazerCobraHidClient_close_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RazerCobraHidClient_displayName @ 117
fn v_RazerCobraHidClient_displayName_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Razer Cobra")}else{left}});
}
Ok(U)
}
// RazerCobraHidClient_isWireless @ 120
fn v_RazerCobraHidClient_isWireless_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// RazerCobraHidClient_maxDpi @ 123
fn v_RazerCobraHidClient_maxDpi_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"DPI_MAX")?);
}
Ok(U)
}
// RazerCobraHidClient_getSupportedPollingRates @ 126
fn v_RazerCobraHidClient_getSupportedPollingRates_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_25=Vec::new();v_v_25.extend(c.items(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"RATES_WIRED")?)?);v_v_25}));
}
Ok(U)
}
// RazerCobraHidClient_getDpiOptions @ 130
fn v_RazerCobraHidClient_getDpiOptions_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_27=Cell::new(U);
store(&v_options_27,c.list(&[]));
{let v_dpi_29=Cell::new(U);store(&v_dpi_29,c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"DPI_MIN")?);'v_loop_28: while c.truth(B(c.cmp(v_dpi_29.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)){c.step()?;'v_loop_28_next: {let _=c.method(v_options_27.get(),S("push"),&[v_dpi_29.get()])?;}let _={let old=v_dpi_29.get();let new=c.add(old,D(1.0));store(&v_dpi_29,new);new};}}
return Ok(v_options_27.get());
}
Ok(U)
}
// callback @ 138
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("firmware"))?])?)
}
// callback @ 141
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 141
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_37,false,Some(this),&[])])?)
}
// RazerCobraHidClient_readStatus @ 136
fn v_RazerCobraHidClient_readStatus_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_31=Cell::new(U);
let v_serial_32=Cell::new(U);
let v_dpi_33=Cell::new(U);
let v_pollingRateHz_34=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_31,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_35,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_31.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_serial_32,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_36,false,Some(this),&[])])?)?);
store(&v_dpi_33,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_DPI_READ")?])?)?])?);
store(&v_pollingRateHz_34,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
return Ok(c.obj(&[(S("brand"),S("Razer")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.literal("{\"family\":\"razer\",\"settingsReady\":true,\"valuesVerified\":true,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"defaultDisplayName\":\"Cobra\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(v_dpi_33.get(),S("x"))?),
(S("dpiY"),c.get(v_dpi_33.get(),S("y"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),v_pollingRateHz_34.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("Wired USB")),
(S("unitId"),{if c.truth(v_serial_32.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSerial")?,U,&[v_serial_32.get()])?}else{Null}}),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[])),
(S("lighting"),c.method(this,S("lightingFromCache"),&[])?),
(S("firmware"),c.list(&[c.concat(&[S("Mouse "),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeFirmwareVersion")?,U,&[v_firmware_31.get()])?,S("")])]))]));
}
Ok(U)
}
// RazerCobraHidClient_setDpi @ 176
fn v_RazerCobraHidClient_setDpi_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_39=Cell::new(U);
let v_dpiY_40=Cell::new(U);
store(&v_dpi_39,arg(args,0));
let v_v_41=arg(args,1);store(&v_dpiY_40,if v_v_41.undef(){v_dpi_39.get()}else{v_v_41});
{
let v_ceiling_42=Cell::new(U);
let v_confirmed_43=Cell::new(U);
store(&v_ceiling_42,c.method(this,S("maxDpi"),&[])?);
{'v_loop_44: for elem in c.items(c.list(&[v_dpi_39.get(),v_dpiY_40.get()]))?{c.step()?;let v_value_45=Cell::new(U);store(&v_value_45,elem);'v_loop_44_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_45.get()])?));if !c.truth(left){B(c.cmp(v_value_45.get(),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_45.get(),v_ceiling_42.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"DPI_MIN")?,S(" and "),c.method(v_ceiling_42.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}}}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiCommand")?,U,&[v_dpi_39.get(),v_dpiY_40.get()])?])?)?;
store(&v_confirmed_43,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_DPI_READ")?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_43.get(),S("x"))?,v_dpi_39.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_43.get(),S("y"))?,v_dpiY_40.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_43.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_39.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_43.get(),S("x"))?);
}
Ok(U)
}
// RazerCobraHidClient_setPollingRate @ 190
fn v_RazerCobraHidClient_setPollingRate_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_47=Cell::new(U);
store(&v_pollingRateHz_47,arg(args,0));
{
let v_confirmed_48=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_47.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.method(v_pollingRateHz_47.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLegacyPollingCommand")?,U,&[v_pollingRateHz_47.get()])?])?)?;
store(&v_confirmed_48,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_48.get(),v_pollingRateHz_47.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmed_48.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(v_pollingRateHz_47.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(v_confirmed_48.get());
}
Ok(U)
}
// callback @ 214
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_50=caps[0];
let v_speed_54=Cell::new(U);
store(&v_speed_54,arg(args,0));
Ok(B(c.eq(v_speed_54.get(),c.get(c.val(v_lighting_50),S("speed"))?)))
}
// RazerCobraHidClient_setLighting @ 206
fn v_RazerCobraHidClient_setLighting_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_50=c.slot(U);
c.assign(v_lighting_50,arg(args,0));
{
let v_effect_51=Cell::new(U);
let v_options_52=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(!c.eq(c.get(c.val(v_lighting_50),S("zone"))?,c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_LIGHTING_ZONE")?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.get(c.val(v_lighting_50),S("zone"))?,S("\" lighting zone.")])])?);
}}
store(&v_effect_51,c.call(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"cobraLightingEffect")?,U,&[c.val(v_lighting_50)])?);
if c.truth(B(!c.truth(v_effect_51.get()))){return Err(c.new_(c.global("Error"),&[S("Pick an effect first.")])?);}
if c.truth({let left=B(!c.eq(c.get(c.val(v_lighting_50),S("speed"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_REACTIVE_SPEEDS")?,S("some"),&[c.func(v_callback_53,false,Some(this),&[v_lighting_50])])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown reactive speed "),c.get(c.val(v_lighting_50),S("speed"))?,S(".")])])?);
}}
store(&v_options_52,c.obj(&[]));
if c.truth(B(!c.eq(c.get(c.val(v_lighting_50),S("color"))?,Null))){let _={let obj=v_options_52.get();let key=S("color");c.set(obj,key,c.get(c.val(v_lighting_50),S("color"))?)?};}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_50),S("color2"))?,Null))){let _={let obj=v_options_52.get();let key=S("color2");c.set(obj,key,c.get(c.val(v_lighting_50),S("color2"))?)?};}
if c.truth(B(!c.eq(c.get(c.val(v_lighting_50),S("speed"))?,Null))){let _={let obj=v_options_52.get();let key=S("speed");c.set(obj,key,c.get(c.val(v_lighting_50),S("speed"))?)?};}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetExtendedEffectCommand")?,U,&[v_effect_51.get(),v_options_52.get()])?,c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_EFFECT_TRANSACTION_ID")?])?)?;
let _={let obj=this;let key=S("lighting");c.set(obj,key,{let v_obj_55=c.obj(&[]);c.copy(v_obj_55,c.val(v_lighting_50))?;v_obj_55})?};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// RazerCobraHidClient_lightingFromCache @ 228
fn v_RazerCobraHidClient_lightingFromCache_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("lighting");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.obj(&[(S("zone"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_LIGHTING_ZONE")?),
(S("modes"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_EFFECT_MODES")?),
(S("mode"),Null),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_COLOR_MODES")?),
(S("dualColorModes"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_DUAL_COLOR_MODES")?),
(S("reactiveModes"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_REACTIVE_MODES")?),
(S("speeds"),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_REACTIVE_SPEEDS")?),
(S("speed"),Null),
(S("writeOnly"),B(true))])}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("lighting"))?);
}
Ok(U)
}
// callback @ 250
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_58=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_58)])?)
}
// RazerCobraHidClient_once @ 244
fn v_RazerCobraHidClient_once_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_58=c.slot(U);
let v_read_59=Cell::new(U);
c.assign(v_key_58,arg(args,0));
store(&v_read_59,arg(args,1));
{
let v_pending_60=Cell::new(U);
let v_started_61=Cell::new(U);
store(&v_pending_60,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_58)])?);
if c.truth(v_pending_60.get()){return Ok(v_pending_60.get());}
store(&v_started_61,c.call(v_read_59.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_58),v_started_61.get()])?;
let _=c.method(v_started_61.get(),S("catch"),&[c.func(v_callback_62,false,Some(this),&[v_key_58])])?;
return Ok(v_started_61.get());
}
Ok(U)
}
// callback @ 254
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_64=caps[0];
let v_transactionId_65=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_command_64),c.val(v_transactionId_65)])?)
}
// callback @ 254
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_64=caps[0];
let v_transactionId_65=caps[1];


Ok(c.method(this,S("exchange"),&[c.val(v_command_64),c.val(v_transactionId_65)])?)
}
// callback @ 255
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerCobraHidClient_request @ 253
fn v_RazerCobraHidClient_request_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_64=c.slot(U);
let v_transactionId_65=c.slot(U);
c.assign(v_command_64,arg(args,0));
let v_v_66=arg(args,1);c.assign(v_transactionId_65,if v_v_66.undef(){c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"COBRA_TRANSACTION_ID")?}else{v_v_66});
{
let v_run_67=Cell::new(U);
store(&v_run_67,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_68,false,Some(this),&[v_command_64,v_transactionId_65]),c.func(v_callback_69,false,Some(this),&[v_command_64,v_transactionId_65])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_67.get(),S("catch"),&[c.func(v_callback_70,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_67.get())?);
}
Ok(U)
}
// RazerCobraHidClient_exchange @ 258
fn v_RazerCobraHidClient_exchange_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_72=Cell::new(U);
let v_transactionId_73=Cell::new(U);
store(&v_command_72,arg(args,0));
store(&v_transactionId_73,arg(args,1));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"encodeRazerRequest")?,U,&[v_command_72.get(),v_transactionId_73.get()])?])?)?;
{let v_attempt_75=Cell::new(U);store(&v_attempt_75,D(0.0));'v_loop_74: while c.truth(B(c.cmp(v_attempt_75.get(),c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_74_next: {{
let v_reply_76=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_cobra_hid",super::m_drivers_razer_cobra_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_reply_76,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?])?)?])?);
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeRazerResponse")?,U,&[v_reply_76.get(),v_command_72.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_77=Cell::new(U);store(&v_error_77,caught);{

if c.truth({let left=B(c.is_a(v_error_77.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?));if c.truth(left){B(c.eq(c.get(v_error_77.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("busy"))?))}else{left}}){return Ok(Flow::Continue);}
return Err(v_error_77.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_74;},Flow::Continue=>{break 'v_loop_74_next;}}}
}}let _={let old=v_attempt_75.get();let new=c.add(old,D(1.0));store(&v_attempt_75,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The mouse stayed busy — it may be asleep or out of range.")])?);
}
Ok(U)
}
// RazerCobraHidClient_copyDataView @ 275
fn v_RazerCobraHidClient_copyDataView_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_79=Cell::new(U);
store(&v_view_79,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_79.get(),S("buffer"))?,S("slice"),&[c.get(v_view_79.get(),S("byteOffset"))?,c.add(c.get(v_view_79.get(),S("byteOffset"))?,c.get(v_view_79.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 279
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_81=caps[0];
let v_resolve_83=Cell::new(U);
store(&v_resolve_83,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_83.get(),c.val(v_milliseconds_81)])?)
}
// RazerCobraHidClient_delay @ 278
fn v_RazerCobraHidClient_delay_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_81=c.slot(U);
c.assign(v_milliseconds_81,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_82,false,Some(this),&[v_milliseconds_81])])?);
}
Ok(U)
}
// RazerCobraHidClient_fields @ 0
fn v_RazerCobraHidClient_fields_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("lighting");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
