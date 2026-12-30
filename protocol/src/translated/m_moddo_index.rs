// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// moddo/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_moddo_index","isValidModdoDpi",c.func(v_isValidModdoDpi_1,false,None,&[]));
c.define("m_moddo_index","moddoDpiOptions",c.func(v_moddoDpiOptions_3,false,None,&[]));
c.define("m_moddo_index","decodeModdoLift",c.func(v_decodeModdoLift_7,false,None,&[]));
c.define("m_moddo_index","encodeModdoLift",c.func(v_encodeModdoLift_9,false,None,&[]));
c.define("m_moddo_index","decodeModdoConfig",c.func(v_decodeModdoConfig_11,false,None,&[]));
c.define("m_moddo_index","encodeModdoConfig",c.func(v_encodeModdoConfig_21,false,None,&[]));
c.define("m_moddo_index","decodeModdoBattery",c.func(v_decodeModdoBattery_25,false,None,&[]));
c.define("m_moddo_index","decodeModdoFirmware",c.func(v_decodeModdoFirmware_32,false,None,&[]));
c.define("m_moddo_index","MODDO_VENDOR_ID",D(12259.0));
c.define("m_moddo_index","MODDO_USAGE_PAGE_VENDOR",D(255.0));
c.define("m_moddo_index","MODDO_USAGE_VENDOR_CONFIG",D(1.0));
c.define("m_moddo_index","MODDO_USAGE_VENDOR_CONFIG_LEGACY",D(2.0));
c.define("m_moddo_index","MODDO_REPORT",c.obj(&[(S("config"),D(2.0)),
(S("firmware"),D(3.0)),
(S("battery"),D(4.0))]));
c.define("m_moddo_index","CONFIG",c.literal("{\"polling\":0,\"lift\":2,\"dpiX\":3,\"dpiY\":5,\"invertSwap\":7,\"angle\":8,\"deepSleep\":10}")?);
c.define("m_moddo_index","MODDO_CONFIG_REPORT_SIZE",D(11.0));
c.define("m_moddo_index","MODDO_SUPPORTED_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_moddo_index","MODDO_DPI_MIN",D(50.0));
c.define("m_moddo_index","MODDO_DPI_MAX",D(26000.0));
c.define("m_moddo_index","MODDO_DPI_STEP",D(50.0));
c.define("m_moddo_index","MODDO_BATTERY_STATUS",c.obj(&[(S("charging"),D(68.0)),
(S("discharging"),D(69.0)),
(S("fullyCharged"),D(70.0)),
(S("fullyDischarged"),D(71.0))]));
c.define("m_moddo_index","MODDO_CHARGER_BATTERY_PRESENT_BIT",D((c.int(D(1.0))<<(c.int(D(0.0))&31))as f64));
Ok(U)
}
// isValidModdoDpi @ 47
fn v_isValidModdoDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?;if c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MAX")?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_2.get())%c.num(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_STEP")?)),D(0.0)))}else{left}});
}
Ok(U)
}
// moddoDpiOptions @ 50
fn v_moddoDpiOptions_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_4=Cell::new(U);
store(&v_values_4,c.list(&[]));
{let v_dpi_6=Cell::new(U);store(&v_dpi_6,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MIN")?);'v_loop_5: while c.truth(B(c.cmp(v_dpi_6.get(),c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_5_next: {let _=c.method(v_values_4.get(),S("push"),&[v_dpi_6.get()])?;}let _={let old=v_dpi_6.get();let new=c.add(old,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_STEP")?);store(&v_dpi_6,new);new};}}
return Ok(v_values_4.get());
}
Ok(U)
}
// decodeModdoLift @ 56
fn v_decodeModdoLift_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_8=Cell::new(U);
store(&v_raw_8,arg(args,0));
{

if c.truth(B(c.eq(v_raw_8.get(),D(1.0)))){return Ok(S("Medium"));}
if c.truth(B(c.eq(v_raw_8.get(),D(2.0)))){return Ok(S("High"));}
return Ok(Null);
}
Ok(U)
}
// encodeModdoLift @ 63
fn v_encodeModdoLift_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_10=Cell::new(U);
store(&v_value_10,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_value_10.get(),S("Medium")))){D(1.0)}else{D(2.0)}});
}
Ok(U)
}
// callback @ 77
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_12=caps[0];
let v_view_13=caps[1];
let v_offset_18=Cell::new(U);
store(&v_offset_18,arg(args,0));
Ok({if c.truth(B(c.cmp(v_offset_18.get(),c.get(c.val(v_payload_12),S("length"))?)<0.0)){c.method(c.val(v_view_13),S("getUint8"),&[v_offset_18.get()])?}else{D(0.0)}})
}
// callback @ 78
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_12=caps[0];
let v_view_13=caps[1];
let v_offset_20=Cell::new(U);
store(&v_offset_20,arg(args,0));
Ok({if c.truth(B(c.cmp(c.add(v_offset_20.get(),D(2.0)),c.get(c.val(v_payload_12),S("length"))?)<=0.0)){c.method(c.val(v_view_13),S("getInt16"),&[v_offset_20.get(),B(true)])?}else{D(0.0)}})
}
// decodeModdoConfig @ 72
fn v_decodeModdoConfig_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_12=c.slot(U);
c.assign(v_payload_12,arg(args,0));
{
let v_view_13=c.slot(U);
let v_u8_14=Cell::new(U);
let v_i16_15=Cell::new(U);
let v_config_16=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_12),S("length"))?,D(7.0))<0.0)){return Ok(Null);}
c.assign(v_view_13,c.new_(c.global("DataView"),&[c.get(c.val(v_payload_12),S("buffer"))?,c.get(c.val(v_payload_12),S("byteOffset"))?,c.get(c.val(v_payload_12),S("byteLength"))?])?);
store(&v_u8_14,c.func(v_callback_17,false,Some(this),&[v_payload_12,v_view_13]));
store(&v_i16_15,c.func(v_callback_19,false,Some(this),&[v_payload_12,v_view_13]));
store(&v_config_16,c.obj(&[(S("polling"),c.method(c.val(v_view_13),S("getUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("polling"))?,B(true)])?),
(S("lift"),c.method(c.val(v_view_13),S("getUint8"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("lift"))?])?),
(S("dpiX"),c.method(c.val(v_view_13),S("getUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("dpiX"))?,B(true)])?),
(S("dpiY"),c.method(c.val(v_view_13),S("getUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("dpiY"))?,B(true)])?),
(S("invertSwap"),c.call(v_u8_14.get(),U,&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("invertSwap"))?])?),
(S("angle"),c.call(v_i16_15.get(),U,&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("angle"))?])?),
(S("deepSleep"),c.call(v_u8_14.get(),U,&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("deepSleep"))?])?)]));
if c.truth({let left={let left=B(c.cmp(c.get(v_config_16.get(),S("polling"))?,D(0.0))<=0.0);if !c.truth(left){B(c.cmp(c.get(v_config_16.get(),S("dpiX"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_config_16.get(),S("dpiX"))?,c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_DPI_MAX")?)>0.0)}else{left}}){return Ok(Null);}
return Ok(v_config_16.get());
}
Ok(U)
}
// encodeModdoConfig @ 93
fn v_encodeModdoConfig_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_22=Cell::new(U);
store(&v_config_22,arg(args,0));
{
let v_buffer_23=Cell::new(U);
let v_view_24=Cell::new(U);
store(&v_buffer_23,c.new_(c.global("Uint8Array"),&[c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_CONFIG_REPORT_SIZE")?])?);
store(&v_view_24,c.new_(c.global("DataView"),&[c.get(v_buffer_23.get(),S("buffer"))?])?);
let _=c.method(v_view_24.get(),S("setUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("polling"))?,c.get(v_config_22.get(),S("polling"))?,B(true)])?;
let _=c.method(v_view_24.get(),S("setUint8"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("lift"))?,c.get(v_config_22.get(),S("lift"))?])?;
let _=c.method(v_view_24.get(),S("setUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("dpiX"))?,c.get(v_config_22.get(),S("dpiX"))?,B(true)])?;
let _=c.method(v_view_24.get(),S("setUint16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("dpiY"))?,c.get(v_config_22.get(),S("dpiY"))?,B(true)])?;
let _=c.method(v_view_24.get(),S("setUint8"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("invertSwap"))?,c.get(v_config_22.get(),S("invertSwap"))?])?;
let _=c.method(v_view_24.get(),S("setInt16"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("angle"))?,c.get(v_config_22.get(),S("angle"))?,B(true)])?;
let _=c.method(v_view_24.get(),S("setUint8"),&[c.get(c.load("m_moddo_index",super::m_moddo_index::init,"CONFIG")?,S("deepSleep"))?,c.get(v_config_22.get(),S("deepSleep"))?])?;
return Ok(v_buffer_23.get());
}
Ok(U)
}
// decodeModdoBattery @ 105
fn v_decodeModdoBattery_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_26=Cell::new(U);
store(&v_payload_26,arg(args,0));
{
let v_remaining_27=Cell::new(U);
let v_status_28=Cell::new(U);
let v_chargerStatus_29=Cell::new(U);
let v_percent_30=Cell::new(U);
let v_state_31=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_26.get(),S("length"))?,D(4.0))<0.0)){return Ok(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))]));}
store(&v_remaining_27,c.get(v_payload_26.get(),D(0.0))?);
store(&v_status_28,c.get(v_payload_26.get(),D(2.0))?);
store(&v_chargerStatus_29,c.get(v_payload_26.get(),D(3.0))?);
if c.truth(B(c.eq(D((c.int(v_chargerStatus_29.get())&c.int(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_CHARGER_BATTERY_PRESENT_BIT")?))as f64),D(0.0)))){{

return Ok(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))]));
}}
store(&v_percent_30,{if c.truth(B(c.cmp(v_remaining_27.get(),D(100.0))>0.0)){Null}else{v_remaining_27.get()}});
store(&v_state_31,{if c.truth(B(c.eq(v_status_28.get(),c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_BATTERY_STATUS")?,S("charging"))?))){S("Charging")}else{{if c.truth(B(c.eq(v_status_28.get(),c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_BATTERY_STATUS")?,S("fullyCharged"))?))){S("Full")}else{{if c.truth({let left=B(c.eq(v_status_28.get(),c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_BATTERY_STATUS")?,S("discharging"))?));if !c.truth(left){B(c.eq(v_status_28.get(),c.get(c.load("m_moddo_index",super::m_moddo_index::init,"MODDO_BATTERY_STATUS")?,S("fullyDischarged"))?))}else{left}}){S("Discharging")}else{S("Unknown")}}}}}});
return Ok(c.obj(&[(S("percent"),v_percent_30.get()),
(S("state"),v_state_31.get())]));
}
Ok(U)
}
// callback @ 129
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_33=caps[0];
let v_offset_38=Cell::new(U);
store(&v_offset_38,arg(args,0));
{
let v_major_39=Cell::new(U);
let v_minor_40=Cell::new(U);
let v_patch_41=Cell::new(U);
let v_build_42=Cell::new(U);
let v_present_43=Cell::new(U);
store(&v_major_39,c.get(c.val(v_payload_33),v_offset_38.get())?);
store(&v_minor_40,c.get(c.val(v_payload_33),c.add(v_offset_38.get(),D(1.0)))?);
store(&v_patch_41,c.get(c.val(v_payload_33),c.add(v_offset_38.get(),D(2.0)))?);
store(&v_build_42,c.get(c.val(v_payload_33),c.add(v_offset_38.get(),D(3.0)))?);
store(&v_present_43,B(!c.truth({let left={let left={let left=B(c.eq(v_major_39.get(),D(0.0)));if c.truth(left){B(c.eq(v_minor_40.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_patch_41.get(),D(0.0)))}else{left}};if c.truth(left){B(c.eq(v_build_42.get(),D(0.0)))}else{left}})));
return Ok(c.obj(&[(S("text"),c.concat(&[S(""),v_major_39.get(),S("."),v_minor_40.get(),S("."),v_patch_41.get(),S("")])),
(S("present"),v_present_43.get())]));
}
Ok(U)
}
// decodeModdoFirmware @ 125
fn v_decodeModdoFirmware_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_33=c.slot(U);
c.assign(v_payload_33,arg(args,0));
{
let v_version_34=Cell::new(U);
let v_dongle_35=Cell::new(U);
let v_mouse_36=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_33),S("length"))?,D(8.0))<0.0)){return Ok(c.obj(&[(S("mouse"),Null),
(S("dongle"),Null),
(S("dongleConnected"),B(false))]));}
store(&v_version_34,c.func(v_callback_37,false,Some(this),&[v_payload_33]));
store(&v_dongle_35,c.call(v_version_34.get(),U,&[D(0.0)])?);
store(&v_mouse_36,c.call(v_version_34.get(),U,&[D(4.0)])?);
return Ok(c.obj(&[(S("mouse"),{if c.truth(c.get(v_mouse_36.get(),S("present"))?){c.get(v_mouse_36.get(),S("text"))?}else{Null}}),
(S("dongle"),{if c.truth(c.get(v_dongle_35.get(),S("present"))?){c.get(v_dongle_35.get(),S("text"))?}else{Null}}),
(S("dongleConnected"),c.get(v_dongle_35.get(),S("present"))?)]));
}
Ok(U)
}
