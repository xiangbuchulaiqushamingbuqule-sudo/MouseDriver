// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/razer/viper-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_razer_viper_hid","isControlInterface",c.func(v_isControlInterface_1,false,None,&[]));
c.define("m_drivers_razer_viper_hid","VIPER_PRODUCT_ID",D(120.0));
c.define("m_drivers_razer_viper_hid","VIPER_TRANSACTION_ID",D(255.0));
c.define("m_drivers_razer_viper_hid","VIPER_DPI_READ",c.obj(&[(S("commandClass"),D(4.0)),
(S("commandId"),D(133.0)),
(S("dataSize"),D(7.0)),
(S("args"),c.list(&[D(0.0)]))]));
c.define("m_drivers_razer_viper_hid","RATES_WIRED",c.list(&[D(125.0),D(500.0),D(1000.0)]));
c.define("m_drivers_razer_viper_hid","DPI_MIN",D(100.0));
c.define("m_drivers_razer_viper_hid","DPI_MAX",D(8500.0));
c.define("m_drivers_razer_viper_hid","RESPONSE_DELAY_MS",D(100.0));
c.define("m_drivers_razer_viper_hid","RESPONSE_ATTEMPTS",D(6.0));
c.define("m_drivers_razer_viper_hid","RazerViperHidClient",{let class=c.class("RazerViperHidClient",U,c.func(v_RazerViperHidClient_fields_66,false,None,&[]),c.func(v_RazerViperHidClient_constructor_8,false,None,&[]),&[(true,false,"isSupported",c.func(v_RazerViperHidClient_isSupported_10,false,None,&[])),
(false,false,"open",c.func(v_RazerViperHidClient_open_12,true,None,&[])),
(false,false,"close",c.func(v_RazerViperHidClient_close_13,true,None,&[])),
(false,false,"displayName",c.func(v_RazerViperHidClient_displayName_14,false,None,&[])),
(false,false,"isWireless",c.func(v_RazerViperHidClient_isWireless_15,false,None,&[])),
(false,false,"maxDpi",c.func(v_RazerViperHidClient_maxDpi_16,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RazerViperHidClient_getSupportedPollingRates_17,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RazerViperHidClient_getDpiOptions_19,false,None,&[])),
(false,false,"readStatus",c.func(v_RazerViperHidClient_readStatus_23,true,None,&[])),
(false,false,"setDpi",c.func(v_RazerViperHidClient_setDpi_31,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RazerViperHidClient_setPollingRate_39,true,None,&[])),
(false,false,"once",c.func(v_RazerViperHidClient_once_42,false,None,&[])),
(false,false,"request",c.func(v_RazerViperHidClient_request_48,true,None,&[])),
(false,false,"exchange",c.func(v_RazerViperHidClient_exchange_54,true,None,&[])),
(false,false,"copyDataView",c.func(v_RazerViperHidClient_copyDataView_60,false,None,&[])),
(false,false,"delay",c.func(v_RazerViperHidClient_delay_62,false,None,&[]))]);class});
Ok(U)
}
// isControlInterface @ 27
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
// RazerViperHidClient_constructor @ 35
fn v_RazerViperHidClient_constructor_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_9=Cell::new(U);
store(&v_device_9,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_9.get())?};
}
Ok(U)
}
// RazerViperHidClient_isSupported @ 38
fn v_RazerViperHidClient_isSupported_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_11=Cell::new(U);
store(&v_device_11,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_11.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("razer"))?));if c.truth(left){B(c.eq(c.get(v_device_11.get(),S("productId"))?,c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"VIPER_PRODUCT_ID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"isControlInterface")?,U,&[v_device_11.get()])?}else{left}});
}
Ok(U)
}
// RazerViperHidClient_open @ 43
fn v_RazerViperHidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// RazerViperHidClient_close @ 51
fn v_RazerViperHidClient_close_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.method(c.get(this,S("staticReads"))?,S("clear"),&[])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RazerViperHidClient_displayName @ 56
fn v_RazerViperHidClient_displayName_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("Razer Viper")}else{left}});
}
Ok(U)
}
// RazerViperHidClient_isWireless @ 59
fn v_RazerViperHidClient_isWireless_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// RazerViperHidClient_maxDpi @ 62
fn v_RazerViperHidClient_maxDpi_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"DPI_MAX")?);
}
Ok(U)
}
// RazerViperHidClient_getSupportedPollingRates @ 65
fn v_RazerViperHidClient_getSupportedPollingRates_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"RATES_WIRED")?)?);v_v_18}));
}
Ok(U)
}
// RazerViperHidClient_getDpiOptions @ 69
fn v_RazerViperHidClient_getDpiOptions_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_20=Cell::new(U);
store(&v_options_20,c.list(&[]));
{let v_dpi_22=Cell::new(U);store(&v_dpi_22,c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"DPI_MIN")?);'v_loop_21: while c.truth(B(c.cmp(v_dpi_22.get(),c.method(this,S("maxDpi"),&[])?)<=0.0)){c.step()?;'v_loop_21_next: {let _=c.method(v_options_20.get(),S("push"),&[v_dpi_22.get()])?;}let _={let old=v_dpi_22.get();let new=c.add(old,D(1.0));store(&v_dpi_22,new);new};}}
return Ok(v_options_20.get());
}
Ok(U)
}
// callback @ 77
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("firmware"))?])?)
}
// callback @ 80
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 80
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("serial"))?])?,S("catch"),&[c.func(v_callback_30,false,Some(this),&[])])?)
}
// RazerViperHidClient_readStatus @ 75
fn v_RazerViperHidClient_readStatus_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_24=Cell::new(U);
let v_serial_25=Cell::new(U);
let v_dpi_26=Cell::new(U);
let v_pollingRateHz_27=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_24,c.wait(c.method(this,S("once"),&[S("firmware"),c.func(v_callback_28,false,Some(this),&[])])?)?);
if c.truth(B(!c.truth(v_firmware_24.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report a firmware version.")])?);}
store(&v_serial_25,c.wait(c.method(this,S("once"),&[S("serial"),c.func(v_callback_29,false,Some(this),&[])])?)?);
store(&v_dpi_26,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"VIPER_DPI_READ")?])?)?])?);
store(&v_pollingRateHz_27,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
return Ok(c.obj(&[(S("brand"),S("Razer")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.literal("{\"family\":\"razer\",\"settingsReady\":true,\"valuesVerified\":true,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true,\"defaultDisplayName\":\"Viper\"}")?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(v_dpi_26.get(),S("x"))?),
(S("dpiY"),c.get(v_dpi_26.get(),S("y"))?),
(S("supportsSeparateDpiAxes"),B(true)),
(S("pollingRateHz"),v_pollingRateHz_27.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("Wired USB")),
(S("unitId"),{if c.truth(v_serial_25.get()){c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeSerial")?,U,&[v_serial_25.get()])?}else{Null}}),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[])),
(S("firmware"),c.list(&[c.concat(&[S("Mouse "),c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeFirmwareVersion")?,U,&[v_firmware_24.get()])?,S("")])]))]));
}
Ok(U)
}
// RazerViperHidClient_setDpi @ 114
fn v_RazerViperHidClient_setDpi_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_32=Cell::new(U);
let v_dpiY_33=Cell::new(U);
store(&v_dpi_32,arg(args,0));
let v_v_34=arg(args,1);store(&v_dpiY_33,if v_v_34.undef(){v_dpi_32.get()}else{v_v_34});
{
let v_ceiling_35=Cell::new(U);
let v_confirmed_36=Cell::new(U);
store(&v_ceiling_35,c.method(this,S("maxDpi"),&[])?);
{'v_loop_37: for elem in c.items(c.list(&[v_dpi_32.get(),v_dpiY_33.get()]))?{c.step()?;let v_value_38=Cell::new(U);store(&v_value_38,elem);'v_loop_37_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_38.get()])?));if !c.truth(left){B(c.cmp(v_value_38.get(),c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_38.get(),v_ceiling_35.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be a whole number between "),c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"DPI_MIN")?,S(" and "),c.method(v_ceiling_35.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
}}}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetDpiCommand")?,U,&[v_dpi_32.get(),v_dpiY_33.get()])?])?)?;
store(&v_confirmed_36,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"VIPER_DPI_READ")?])?)?])?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_36.get(),S("x"))?,v_dpi_32.get()));if !c.truth(left){B(!c.eq(c.get(v_confirmed_36.get(),S("y"))?,v_dpiY_33.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_36.get(),S("x"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(v_dpi_32.get(),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_36.get(),S("x"))?);
}
Ok(U)
}
// RazerViperHidClient_setPollingRate @ 128
fn v_RazerViperHidClient_setPollingRate_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_40=Cell::new(U);
store(&v_pollingRateHz_40,arg(args,0));
{
let v_confirmed_41=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_40.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),c.method(v_pollingRateHz_40.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz on this connection.")])])?);
}}
let _=c.wait(c.method(this,S("request"),&[c.call(c.load("m_razer_codec",super::m_razer_codec::init,"razerSetLegacyPollingCommand")?,U,&[v_pollingRateHz_40.get()])?])?)?;
store(&v_confirmed_41,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeLegacyPollingRate")?,U,&[c.wait(c.method(this,S("request"),&[c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_READ")?,S("pollingRate"))?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_41.get(),v_pollingRateHz_40.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(v_confirmed_41.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(v_pollingRateHz_40.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(v_confirmed_41.get());
}
Ok(U)
}
// callback @ 145
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_43=caps[0];


Ok(c.method(c.get(this,S("staticReads"))?,S("delete"),&[c.val(v_key_43)])?)
}
// RazerViperHidClient_once @ 139
fn v_RazerViperHidClient_once_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_43=c.slot(U);
let v_read_44=Cell::new(U);
c.assign(v_key_43,arg(args,0));
store(&v_read_44,arg(args,1));
{
let v_pending_45=Cell::new(U);
let v_started_46=Cell::new(U);
store(&v_pending_45,c.method(c.get(this,S("staticReads"))?,S("get"),&[c.val(v_key_43)])?);
if c.truth(v_pending_45.get()){return Ok(v_pending_45.get());}
store(&v_started_46,c.call(v_read_44.get(),U,&[])?);
let _=c.method(c.get(this,S("staticReads"))?,S("set"),&[c.val(v_key_43),v_started_46.get()])?;
let _=c.method(v_started_46.get(),S("catch"),&[c.func(v_callback_47,false,Some(this),&[v_key_43])])?;
return Ok(v_started_46.get());
}
Ok(U)
}
// callback @ 149
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_49=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_command_49)])?)
}
// callback @ 149
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_49=caps[0];


Ok(c.method(this,S("exchange"),&[c.val(v_command_49)])?)
}
// callback @ 150
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RazerViperHidClient_request @ 148
fn v_RazerViperHidClient_request_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_49=c.slot(U);
c.assign(v_command_49,arg(args,0));
{
let v_run_50=Cell::new(U);
store(&v_run_50,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_51,false,Some(this),&[v_command_49]),c.func(v_callback_52,false,Some(this),&[v_command_49])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_50.get(),S("catch"),&[c.func(v_callback_53,false,Some(this),&[])])?)?};
return Ok(c.wait(v_run_50.get())?);
}
Ok(U)
}
// RazerViperHidClient_exchange @ 153
fn v_RazerViperHidClient_exchange_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_55=Cell::new(U);
store(&v_command_55,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?,c.call(c.load("m_razer_codec",super::m_razer_codec::init,"encodeRazerRequest")?,U,&[v_command_55.get(),c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"VIPER_TRANSACTION_ID")?])?])?)?;
{let v_attempt_57=Cell::new(U);store(&v_attempt_57,D(0.0));'v_loop_56: while c.truth(B(c.cmp(v_attempt_57.get(),c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"RESPONSE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_56_next: {{
let v_reply_58=Cell::new(U);
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_razer_viper_hid",super::m_drivers_razer_viper_hid::init,"RESPONSE_DELAY_MS")?])?)?;
store(&v_reply_58,c.method(this,S("copyDataView"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_REPORT_ID")?])?)?])?);
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_razer_codec",super::m_razer_codec::init,"decodeRazerResponse")?,U,&[v_reply_58.get(),v_command_55.get()])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_59=Cell::new(U);store(&v_error_59,caught);{

if c.truth({let left=B(c.is_a(v_error_59.get(),c.load("m_razer_codec",super::m_razer_codec::init,"RazerProtocolError")?));if c.truth(left){B(c.eq(c.get(v_error_59.get(),S("status"))?,c.get(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_STATUS")?,S("busy"))?))}else{left}}){return Ok(Flow::Continue);}
return Err(v_error_59.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_56;},Flow::Continue=>{break 'v_loop_56_next;}}}
}}let _={let old=v_attempt_57.get();let new=c.add(old,D(1.0));store(&v_attempt_57,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The mouse stayed busy — it may be asleep or out of range.")])?);
}
Ok(U)
}
// RazerViperHidClient_copyDataView @ 170
fn v_RazerViperHidClient_copyDataView_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_61=Cell::new(U);
store(&v_view_61,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_61.get(),S("buffer"))?,S("slice"),&[c.get(v_view_61.get(),S("byteOffset"))?,c.add(c.get(v_view_61.get(),S("byteOffset"))?,c.get(v_view_61.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// callback @ 174
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_63=caps[0];
let v_resolve_65=Cell::new(U);
store(&v_resolve_65,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_65.get(),c.val(v_milliseconds_63)])?)
}
// RazerViperHidClient_delay @ 173
fn v_RazerViperHidClient_delay_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_63=c.slot(U);
c.assign(v_milliseconds_63,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_64,false,Some(this),&[v_milliseconds_63])])?);
}
Ok(U)
}
// RazerViperHidClient_fields @ 0
fn v_RazerViperHidClient_fields_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("staticReads");c.set(obj,key,c.new_(c.global("Map"),&[])?)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
