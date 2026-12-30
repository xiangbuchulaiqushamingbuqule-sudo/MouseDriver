// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/moddo/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_moddo_hid","WRITE_SETTLE_MS",D(60.0));
c.define("m_drivers_moddo_hid","WRITE_CONFIRM_ATTEMPTS",D(5.0));
c.define("m_drivers_moddo_hid","ModdoHidClient",{let class=c.class("ModdoHidClient",U,c.func(v_ModdoHidClient_fields_76,false,None,&[]),c.func(v_ModdoHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_ModdoHidClient_isSupported_3,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_ModdoHidClient_supportedPollingRates_10,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_ModdoHidClient_getDpiOptions_12,false,None,&[])),
(false,false,"open",c.func(v_ModdoHidClient_open_13,true,None,&[])),
(false,false,"close",c.func(v_ModdoHidClient_close_14,true,None,&[])),
(false,false,"readStatus",c.func(v_ModdoHidClient_readStatus_15,true,None,&[])),
(false,false,"setDpi",c.func(v_ModdoHidClient_setDpi_28,true,None,&[])),
(false,false,"setPollingRate",c.func(v_ModdoHidClient_setPollingRate_39,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_ModdoHidClient_setLiftOffDistance_46,true,None,&[])),
(false,false,"readConfig",c.func(v_ModdoHidClient_readConfig_54,true,None,&[])),
(false,false,"writeConfig",c.func(v_ModdoHidClient_writeConfig_56,true,None,&[])),
(false,false,"confirmConfig",c.func(v_ModdoHidClient_confirmConfig_58,true,None,&[])),
(false,false,"readBattery",c.func(v_ModdoHidClient_readBattery_63,true,None,&[])),
(false,false,"readFirmware",c.func(v_ModdoHidClient_readFirmware_64,true,None,&[])),
(false,false,"firmwareLines",c.func(v_ModdoHidClient_firmwareLines_65,false,None,&[])),
(false,false,"delay",c.func(v_ModdoHidClient_delay_70,false,None,&[])),
(false,false,"payload",c.func(v_ModdoHidClient_payload_74,false,None,&[]))]);class});
Ok(U)
}
// ModdoHidClient_constructor @ 15
fn v_ModdoHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 21
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasVendorConfig_5=caps[0];
let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_USAGE_PAGE_VENDOR")?));if c.truth(left){{let left=B(c.eq(c.get(v_collection_9.get(),S("usage"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_USAGE_VENDOR_CONFIG")?));if !c.truth(left){B(c.eq(c.get(v_collection_9.get(),S("usage"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_USAGE_VENDOR_CONFIG_LEGACY")?))}else{left}}}else{left}};if !c.truth(left){c.call(c.val(v_hasVendorConfig_5),U,&[c.get(v_collection_9.get(),S("children"))?])?}else{left}})
}
// callback @ 21
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hasVendorConfig_5=caps[0];
let v_collections_7=Cell::new(U);
store(&v_collections_7,arg(args,0));
Ok(c.method(v_collections_7.get(),S("some"),&[c.func(v_callback_8,false,Some(this),&[v_hasVendorConfig_5])])?)
}
// ModdoHidClient_isSupported @ 18
fn v_ModdoHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_hasVendorConfig_5=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_VENDOR_ID")?))){return Ok(B(false));}
c.assign(v_hasVendorConfig_5,c.func(v_callback_6,false,Some(this),&[v_hasVendorConfig_5]));
return Ok(c.call(c.val(v_hasVendorConfig_5),U,&[c.get(v_device_4.get(),S("collections"))?])?);
}
Ok(U)
}
// ModdoHidClient_supportedPollingRates @ 26
fn v_ModdoHidClient_supportedPollingRates_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_SUPPORTED_POLLING_RATES")?)?);v_v_11}));
}
Ok(U)
}
// ModdoHidClient_getDpiOptions @ 29
fn v_ModdoHidClient_getDpiOptions_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_moddo_index",super::m_moddo_index::init,"moddoDpiOptions")?,U,&[])?);
}
Ok(U)
}
// ModdoHidClient_open @ 32
fn v_ModdoHidClient_open_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// ModdoHidClient_close @ 36
fn v_ModdoHidClient_close_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 44
fn v_callback_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 45
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))]))
}
// callback @ 46
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// ModdoHidClient_readStatus @ 40
fn v_ModdoHidClient_readStatus_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_config_16=Cell::new(U);
let v_battery_17=Cell::new(U);
let v_firmware_18=Cell::new(U);
let v_wireless_19=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_config_16,c.wait(c.method(c.method(this,S("readConfig"),&[])?,S("catch"),&[c.func(v_callback_20,false,Some(this),&[])])?)?);
store(&v_battery_17,c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_21,false,Some(this),&[])])?)?);
store(&v_firmware_18,c.wait(c.method(c.method(this,S("readFirmware"),&[])?,S("catch"),&[c.func(v_callback_22,false,Some(this),&[])])?)?);
store(&v_wireless_19,{let left='v_opt_23: {c.get({let optional=v_firmware_18.get();if optional.nil(){break 'v_opt_23 U;}optional},S("dongleConnected"))?};if left.nil(){B(false)}else{left}});
return Ok(c.obj(&[(S("brand"),S("moddoMOUSE")),
(S("name"),S("moddoMOUSE")),
(S("ui"),c.obj(&[(S("family"),S("moddo")),
(S("settingsReady"),B(!c.eq(v_config_16.get(),Null))),
(S("hideLodLow"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),S("moddoMOUSE"))])),
(S("batteryPercent"),c.get(v_battery_17.get(),S("percent"))?),
(S("batteryState"),c.get(v_battery_17.get(),S("state"))?),
(S("dpi"),{let left='v_opt_24: {c.get({let optional=v_config_16.get();if optional.nil(){break 'v_opt_24 U;}optional},S("dpiX"))?};if left.nil(){D(1600.0)}else{left}}),
(S("dpiY"),{let left={let left='v_opt_25: {c.get({let optional=v_config_16.get();if optional.nil(){break 'v_opt_25 U;}optional},S("dpiY"))?};if left.nil(){'v_opt_26: {c.get({let optional=v_config_16.get();if optional.nil(){break 'v_opt_26 U;}optional},S("dpiX"))?}}else{left}};if left.nil(){D(1600.0)}else{left}}),
(S("pollingRateHz"),{let left='v_opt_27: {c.get({let optional=v_config_16.get();if optional.nil(){break 'v_opt_27 U;}optional},S("polling"))?};if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_wireless_19.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_19.get()){S("2.4 GHz receiver")}else{S("USB")}}),
(S("liftOffDistance"),{if c.truth(v_config_16.get()){c.call(c.load("m_moddo_index",super::m_moddo_index::init,"decodeModdoLift")?,U,&[c.get(v_config_16.get(),S("lift"))?])?}else{Null}}),
(S("firmware"),c.method(this,S("firmwareLines"),&[v_firmware_18.get()])?)]));
}
Ok(U)
}
// callback @ 81
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_29=caps[0];
let v_dpiY_30=caps[1];
let v_c_38=Cell::new(U);
store(&v_c_38,arg(args,0));
Ok({let left=B(c.eq(c.get(v_c_38.get(),S("dpiX"))?,c.val(v_dpi_29)));if c.truth(left){B(c.eq(c.get(v_c_38.get(),S("dpiY"))?,c.val(v_dpiY_30)))}else{left}})
}
// ModdoHidClient_setDpi @ 72
fn v_ModdoHidClient_setDpi_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_29=c.slot(U);
let v_dpiY_30=c.slot(U);
c.assign(v_dpi_29,arg(args,0));
let v_v_31=arg(args,1);c.assign(v_dpiY_30,if v_v_31.undef(){c.val(v_dpi_29)}else{v_v_31});
{
let v_config_32=Cell::new(U);
let v_confirmed_33=Cell::new(U);
{'v_loop_34: for elem in c.items(c.list(&[c.val(v_dpi_29),c.val(v_dpiY_30)]))?{c.step()?;let v_value_35=Cell::new(U);store(&v_value_35,elem);'v_loop_34_next: {{

if c.truth(B(!c.truth(c.call(c.load("m_moddo_index",super::m_moddo_index::init,"isValidModdoDpi")?,U,&[v_value_35.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("moddoMOUSE DPI must be "),c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MIN")?,S("–"),c.method(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in "),c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_STEP")?,S(" DPI steps.")])])?);
}}
}}}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_config_32,c.wait(c.method(this,S("readConfig"),&[])?)?);
let _=c.wait(c.method(this,S("writeConfig"),&[{let v_obj_36=c.obj(&[]);c.copy(v_obj_36,v_config_32.get())?;
c.set(v_obj_36,S("dpiX"),c.val(v_dpi_29))?;
c.set(v_obj_36,S("dpiY"),c.val(v_dpiY_30))?;v_obj_36}])?)?;
store(&v_confirmed_33,c.wait(c.method(this,S("confirmConfig"),&[c.func(v_callback_37,false,Some(this),&[v_dpi_29,v_dpiY_30])])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_33.get(),S("dpiX"))?,c.val(v_dpi_29)));if !c.truth(left){B(!c.eq(c.get(v_confirmed_33.get(),S("dpiY"))?,c.val(v_dpiY_30)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_33.get(),S("dpiX"))?,S("toLocaleString"),&[S("en-US")])?,S(" DPI instead of "),c.method(c.val(v_dpi_29),S("toLocaleString"),&[S("en-US")])?,S(".")])])?);
}}
return Ok(c.get(v_confirmed_33.get(),S("dpiX"))?);
}
Ok(U)
}
// callback @ 94
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_40=caps[0];
let v_c_45=Cell::new(U);
store(&v_c_45,arg(args,0));
Ok(B(c.eq(c.get(v_c_45.get(),S("polling"))?,c.val(v_rate_40))))
}
// ModdoHidClient_setPollingRate @ 87
fn v_ModdoHidClient_setPollingRate_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_40=c.slot(U);
c.assign(v_rate_40,arg(args,0));
{
let v_config_41=Cell::new(U);
let v_confirmed_42=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_SUPPORTED_POLLING_RATES")?,S("includes"),&[c.val(v_rate_40)])?))){{

return Err(c.new_(c.global("Error"),&[S("moddoMOUSE supports 125, 250, 500, or 1000 Hz report rate.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_config_41,c.wait(c.method(this,S("readConfig"),&[])?)?);
let _=c.wait(c.method(this,S("writeConfig"),&[{let v_obj_43=c.obj(&[]);c.copy(v_obj_43,v_config_41.get())?;
c.set(v_obj_43,S("polling"),c.val(v_rate_40))?;v_obj_43}])?)?;
store(&v_confirmed_42,c.wait(c.method(this,S("confirmConfig"),&[c.func(v_callback_44,false,Some(this),&[v_rate_40])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_42.get(),S("polling"))?,c.val(v_rate_40)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.method(c.get(v_confirmed_42.get(),S("polling"))?,S("toLocaleString"),&[S("en-US")])?,S(" Hz instead of "),c.method(c.val(v_rate_40),S("toLocaleString"),&[S("en-US")])?,S(" Hz.")])])?);
}}
return Ok(c.get(v_confirmed_42.get(),S("polling"))?);
}
Ok(U)
}
// callback @ 108
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encoded_48=caps[0];
let v_c_53=Cell::new(U);
store(&v_c_53,arg(args,0));
Ok(B(c.eq(c.get(v_c_53.get(),S("lift"))?,c.val(v_encoded_48))))
}
// ModdoHidClient_setLiftOffDistance @ 100
fn v_ModdoHidClient_setLiftOffDistance_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_47=Cell::new(U);
store(&v_value_47,arg(args,0));
{
let v_encoded_48=c.slot(U);
let v_config_49=Cell::new(U);
let v_confirmed_50=Cell::new(U);
if c.truth(B(c.eq(v_value_47.get(),S("Low")))){{

return Err(c.new_(c.global("Error"),&[S("The moddoMOUSE supports 1 mm (Medium) or 2 mm (High) lift-off distance.")])?);
}}
c.assign(v_encoded_48,c.call(c.load("m_moddo_index",super::m_moddo_index::init,"encodeModdoLift")?,U,&[v_value_47.get()])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_config_49,c.wait(c.method(this,S("readConfig"),&[])?)?);
let _=c.wait(c.method(this,S("writeConfig"),&[{let v_obj_51=c.obj(&[]);c.copy(v_obj_51,v_config_49.get())?;
c.set(v_obj_51,S("lift"),c.val(v_encoded_48))?;v_obj_51}])?)?;
store(&v_confirmed_50,c.wait(c.method(this,S("confirmConfig"),&[c.func(v_callback_52,false,Some(this),&[v_encoded_48])])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_50.get(),S("lift"))?,c.val(v_encoded_48)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=c.call(c.load("m_moddo_index",super::m_moddo_index::init,"decodeModdoLift")?,U,&[c.get(v_confirmed_50.get(),S("lift"))?])?;if left.nil(){S("an unknown")}else{left}},S(" lift-off distance instead of "),v_value_47.get(),S(".")])])?);
}}
}
Ok(U)
}
// ModdoHidClient_readConfig @ 116
fn v_ModdoHidClient_readConfig_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_config_55=Cell::new(U);
store(&v_config_55,c.call(c.load("m_moddo_index",super::m_moddo_index::init,"decodeModdoConfig")?,U,&[c.method(this,S("payload"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_REPORT")?,S("config"))?])?)?])?])?);
if c.truth(B(!c.truth(v_config_55.get()))){return Err(c.new_(c.global("Error"),&[S("moddoMOUSE settings are not ready yet — wake the mouse and try again.")])?);}
return Ok(v_config_55.get());
}
Ok(U)
}
// ModdoHidClient_writeConfig @ 122
fn v_ModdoHidClient_writeConfig_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_57=Cell::new(U);
store(&v_config_57,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_REPORT")?,S("config"))?,c.call(c.load("m_moddo_index",super::m_moddo_index::init,"encodeModdoConfig")?,U,&[v_config_57.get()])?])?)?;
}
Ok(U)
}
// ModdoHidClient_confirmConfig @ 126
fn v_ModdoHidClient_confirmConfig_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_matches_59=Cell::new(U);
store(&v_matches_59,arg(args,0));
{
let v_config_60=Cell::new(U);
store(&v_config_60,c.wait(c.method(this,S("readConfig"),&[])?)?);
{let v_attempt_62=Cell::new(U);store(&v_attempt_62,D(1.0));'v_loop_61: while c.truth({let left=B(c.cmp(v_attempt_62.get(),c.load("m_drivers_moddo_hid",super::m_drivers_moddo_hid::init,"WRITE_CONFIRM_ATTEMPTS")?)<0.0);if c.truth(left){B(!c.truth(c.call(v_matches_59.get(),U,&[v_config_60.get()])?))}else{left}}){c.step()?;'v_loop_61_next: {{

let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_moddo_hid",super::m_drivers_moddo_hid::init,"WRITE_SETTLE_MS")?])?)?;
let _={store(&v_config_60,c.wait(c.method(this,S("readConfig"),&[])?)?)};
}}let _={let old=v_attempt_62.get();let new=c.add(old,D(1.0));store(&v_attempt_62,new);new};}}
return Ok(v_config_60.get());
}
Ok(U)
}
// ModdoHidClient_readBattery @ 134
fn v_ModdoHidClient_readBattery_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_moddo_index",super::m_moddo_index::init,"decodeModdoBattery")?,U,&[c.method(this,S("payload"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_REPORT")?,S("battery"))?])?)?])?])?);
}
Ok(U)
}
// ModdoHidClient_readFirmware @ 137
fn v_ModdoHidClient_readFirmware_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_moddo_index",super::m_moddo_index::init,"decodeModdoFirmware")?,U,&[c.method(this,S("payload"),&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_REPORT")?,S("firmware"))?])?)?])?])?);
}
Ok(U)
}
// ModdoHidClient_firmwareLines @ 140
fn v_ModdoHidClient_firmwareLines_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_firmware_66=Cell::new(U);
store(&v_firmware_66,arg(args,0));
{
let v_lines_67=Cell::new(U);
store(&v_lines_67,c.list(&[{if c.truth('v_opt_68: {c.get({let optional=v_firmware_66.get();if optional.nil(){break 'v_opt_68 U;}optional},S("mouse"))?}){c.concat(&[S("Mouse v"),c.get(v_firmware_66.get(),S("mouse"))?,S("")])}else{S("Mouse firmware unavailable")}}]));
if c.truth('v_opt_69: {c.get({let optional=v_firmware_66.get();if optional.nil(){break 'v_opt_69 U;}optional},S("dongle"))?}){let _=c.method(v_lines_67.get(),S("push"),&[c.concat(&[S("Dongle v"),c.get(v_firmware_66.get(),S("dongle"))?,S("")])])?;}
return Ok(v_lines_67.get());
}
Ok(U)
}
// callback @ 147
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_71=caps[0];
let v_resolve_73=Cell::new(U);
store(&v_resolve_73,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_73.get(),c.val(v_milliseconds_71)])?)
}
// ModdoHidClient_delay @ 146
fn v_ModdoHidClient_delay_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_71=c.slot(U);
c.assign(v_milliseconds_71,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_72,false,Some(this),&[v_milliseconds_71])])?);
}
Ok(U)
}
// ModdoHidClient_payload @ 150
fn v_ModdoHidClient_payload_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_75=Cell::new(U);
store(&v_view_75,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_75.get(),S("buffer"))?,c.add(c.get(v_view_75.get(),S("byteOffset"))?,D(1.0)),c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num(c.get(v_view_75.get(),S("byteLength"))?)-c.num(D(1.0)))])?])?);
}
Ok(U)
}
// ModdoHidClient_fields @ 0
fn v_ModdoHidClient_fields_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
