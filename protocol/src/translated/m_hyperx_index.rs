// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hyperx/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hyperx_index","encodeDpi",c.func(v_encodeDpi_1,false,None,&[]));
c.define("m_hyperx_index","decodeDpi",c.func(v_decodeDpi_3,false,None,&[]));
c.define("m_hyperx_index","isValidDpi",c.func(v_isValidDpi_5,false,None,&[]));
c.define("m_hyperx_index","dpiOptions",c.func(v_dpiOptions_7,false,None,&[]));
c.define("m_hyperx_index","decodeLod",c.func(v_decodeLod_11,false,None,&[]));
c.define("m_hyperx_index","encodeLod",c.func(v_encodeLod_13,false,None,&[]));
c.define("m_hyperx_index","decodeConnection",c.func(v_decodeConnection_15,false,None,&[]));
c.define("m_hyperx_index","bcdByte",c.func(v_bcdByte_17,false,None,&[]));
c.define("m_hyperx_index","decodeHardwareInfo",c.func(v_decodeHardwareInfo_19,false,None,&[]));
c.define("m_hyperx_index","decodeBattery",c.func(v_decodeBattery_31,false,None,&[]));
c.define("m_hyperx_index","decodeDpiSettings",c.func(v_decodeDpiSettings_36,false,None,&[]));
c.define("m_hyperx_index","encodeSetPollingRate",c.func(v_encodeSetPollingRate_44,false,None,&[]));
c.define("m_hyperx_index","encodeSetDpi",c.func(v_encodeSetDpi_48,false,None,&[]));
c.define("m_hyperx_index","encodeSelectProfile",c.func(v_encodeSelectProfile_53,false,None,&[]));
c.define("m_hyperx_index","encodeEnableProfiles",c.func(v_encodeEnableProfiles_56,false,None,&[]));
c.define("m_hyperx_index","encodeSetLod",c.func(v_encodeSetLod_59,false,None,&[]));
c.define("m_hyperx_index","encodeSave",c.func(v_encodeSave_63,false,None,&[]));
c.define("m_hyperx_index","HYPERX_VENDOR_ID_KINGSTON",D(2385.0));
c.define("m_hyperx_index","HYPERX_VENDOR_ID_HP",D(1008.0));
c.define("m_hyperx_index","HYPERX_USAGE_PAGE",D(65280.0));
c.define("m_hyperx_index","HYPERX_USAGE",D(1.0));
c.define("m_hyperx_index","HYPERX_PULSEFIRE_HASTE_KINGSTON_PIDS",c.new_(c.global("Set"),&[c.list(&[D(5927.0)])])?);
c.define("m_hyperx_index","HYPERX_PULSEFIRE_HASTE_HP_PIDS",c.new_(c.global("Set"),&[c.list(&[D(3983.0),D(1166.0),D(654.0)])])?);
c.define("m_hyperx_index","HYPERX_PULSEFIRE_HASTE_PIDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_67=Vec::new();v_v_67.extend(c.items(c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_PULSEFIRE_HASTE_KINGSTON_PIDS")?)?);v_v_67.extend(c.items(c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_PULSEFIRE_HASTE_HP_PIDS")?)?);v_v_67})])?);
c.define("m_hyperx_index","HYPERX_PIDS",c.load("m_hyperx_index",super::m_hyperx_index::init,"HYPERX_PULSEFIRE_HASTE_PIDS")?);
c.define("m_hyperx_index","CMD",c.literal("{\"GET_CONNECTION\":70,\"GET_HARDWARE_INFO\":80,\"GET_BATTERY\":81,\"GET_LED\":82,\"GET_DPI\":83,\"GET_BUTTONS\":84,\"SET_POLLING_RATE\":208,\"SET_DPI\":211,\"SET_LED\":210,\"SET_BUTTON\":212,\"SAVE\":222}")?);
c.define("m_hyperx_index","POLLING_RATE_ENCODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(0.0)]),c.list(&[D(250.0),D(1.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(3.0)])])])?);
c.define("m_hyperx_index","POLLING_RATE_DECODE",c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_72=Vec::new();v_v_72.extend(c.items(c.load("m_hyperx_index",super::m_hyperx_index::init,"POLLING_RATE_ENCODE")?)?);v_v_72}),S("map"),&[c.func(v_callback_68,false,Some(this),&[])])?])?);
c.define("m_hyperx_index","SUPPORTED_POLLING_RATES",c.list(&{let mut v_v_73=Vec::new();v_v_73.extend(c.items(c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"POLLING_RATE_ENCODE")?,S("keys"),&[])?)?);v_v_73}));
c.define("m_hyperx_index","DPI_STEP",D(100.0));
c.define("m_hyperx_index","DPI_MIN",D(200.0));
c.define("m_hyperx_index","DPI_MAX",D(16000.0));
c.define("m_hyperx_index","LOD_ENCODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[S("Low"),D(1.0)]),c.list(&[S("High"),D(2.0)])])])?);
c.define("m_hyperx_index","LOD_DECODE",c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_78=Vec::new();v_v_78.extend(c.items(c.load("m_hyperx_index",super::m_hyperx_index::init,"LOD_ENCODE")?)?);v_v_78}),S("map"),&[c.func(v_callback_74,false,Some(this),&[])])?])?);
c.define("m_hyperx_index","CONNECTION_TYPE_DECODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),S("Wireless")]),c.list(&[D(2.0),S("Wired")])])])?);
Ok(U)
}
// encodeDpi @ 92
fn v_encodeDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_2.get())/c.num(c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_STEP")?))])?);
}
Ok(U)
}
// decodeDpi @ 95
fn v_decodeDpi_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_4=Cell::new(U);
store(&v_encoded_4,arg(args,0));
{

return Ok(D(c.num(v_encoded_4.get())*c.num(c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_STEP")?)));
}
Ok(U)
}
// isValidDpi @ 98
fn v_isValidDpi_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
store(&v_dpi_6,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_6.get()])?;if c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_6.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_MAX")?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_6.get())%c.num(c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_STEP")?)),D(0.0)))}else{left}});
}
Ok(U)
}
// dpiOptions @ 102
fn v_dpiOptions_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_8=Cell::new(U);
store(&v_options_8,c.list(&[]));
{let v_dpi_10=Cell::new(U);store(&v_dpi_10,c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_MIN")?);'v_loop_9: while c.truth(B(c.cmp(v_dpi_10.get(),c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_MAX")?)<=0.0)){c.step()?;'v_loop_9_next: {{

let _=c.method(v_options_8.get(),S("push"),&[v_dpi_10.get()])?;
}}let _={let old=v_dpi_10.get();let new=c.add(old,c.load("m_hyperx_index",super::m_hyperx_index::init,"DPI_STEP")?);store(&v_dpi_10,new);new};}}
return Ok(v_options_8.get());
}
Ok(U)
}
// decodeLod @ 114
fn v_decodeLod_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_12=Cell::new(U);
store(&v_encoded_12,arg(args,0));
{

return Ok({let left=c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"LOD_DECODE")?,S("get"),&[v_encoded_12.get()])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// encodeLod @ 117
fn v_encodeLod_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_distance_14=Cell::new(U);
store(&v_distance_14,arg(args,0));
{

return Ok({let left=c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"LOD_ENCODE")?,S("get"),&[v_distance_14.get()])?;if left.nil(){D(1.0)}else{left}});
}
Ok(U)
}
// decodeConnection @ 124
fn v_decodeConnection_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_16=Cell::new(U);
store(&v_raw_16,arg(args,0));
{

if c.truth({let left=B(c.cmp(c.get(v_raw_16.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_raw_16.get(),D(0.0))?,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_CONNECTION"))?))}else{left}}){return Ok(Null);}
return Ok({let left=c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"CONNECTION_TYPE_DECODE")?,S("get"),&[c.get(v_raw_16.get(),D(3.0))?])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// bcdByte @ 130
fn v_bcdByte_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_18=Cell::new(U);
store(&v_byte_18,arg(args,0));
{

return Ok(c.add(D(c.num(D((c.int(D((c.int(v_byte_18.get())>>(c.int(D(4.0))&31))as f64))&c.int(D(15.0)))as f64))*c.num(D(10.0))),D((c.int(v_byte_18.get())&c.int(D(15.0)))as f64)));
}
Ok(U)
}
// decodeHardwareInfo @ 145
fn v_decodeHardwareInfo_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_20=Cell::new(U);
store(&v_raw_20,arg(args,0));
{
let v_productId_21=Cell::new(U);
let v_vendorId_22=Cell::new(U);
let v_major_23=Cell::new(U);
let v_minor_24=Cell::new(U);
let v_revision_25=Cell::new(U);
let v_build_26=Cell::new(U);
let v_firmware_27=Cell::new(U);
let v_nameEnd_28=Cell::new(U);
let v_product_29=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_raw_20.get(),S("length"))?,D(32.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_raw_20.get(),D(0.0))?,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_HARDWARE_INFO"))?))}else{left}}){return Ok(Null);}
store(&v_productId_21,D((c.int(c.get(v_raw_20.get(),D(4.0))?)|c.int(D((c.int(c.get(v_raw_20.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_vendorId_22,D((c.int(c.get(v_raw_20.get(),D(6.0))?)|c.int(D((c.int(c.get(v_raw_20.get(),D(7.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_major_23,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"bcdByte")?,U,&[c.get(v_raw_20.get(),D(11.0))?])?);
store(&v_minor_24,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"bcdByte")?,U,&[c.get(v_raw_20.get(),D(10.0))?])?);
store(&v_revision_25,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"bcdByte")?,U,&[c.get(v_raw_20.get(),D(9.0))?])?);
store(&v_build_26,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"bcdByte")?,U,&[c.get(v_raw_20.get(),D(8.0))?])?);
store(&v_firmware_27,c.concat(&[S(""),v_major_23.get(),S("."),v_minor_24.get(),S("."),v_revision_25.get(),S("."),v_build_26.get(),S("")]));
store(&v_nameEnd_28,D(20.0));
{'v_loop_30: while c.truth({let left=B(c.cmp(v_nameEnd_28.get(),c.get(v_raw_20.get(),S("length"))?)<0.0);if c.truth(left){B(!c.eq(c.get(v_raw_20.get(),v_nameEnd_28.get())?,D(0.0)))}else{left}}){c.step()?;'v_loop_30_next: {let _={let old=v_nameEnd_28.get();let new=c.add(old,D(1.0));store(&v_nameEnd_28,new);old};}}}
store(&v_product_29,c.method(c.new_(c.global("TextDecoder"),&[])?,S("decode"),&[c.method(v_raw_20.get(),S("slice"),&[D(20.0),v_nameEnd_28.get()])?])?);
return Ok(c.obj(&[(S("vendorId"),v_vendorId_22.get()),
(S("productId"),v_productId_21.get()),
(S("firmware"),v_firmware_27.get()),
(S("product"),v_product_29.get())]));
}
Ok(U)
}
// decodeBattery @ 172
fn v_decodeBattery_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_32=Cell::new(U);
store(&v_raw_32,arg(args,0));
{
let v_percent_33=Cell::new(U);
let v_status_34=Cell::new(U);
let v_state_35=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_raw_32.get(),S("length"))?,D(6.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_raw_32.get(),D(0.0))?,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_BATTERY"))?))}else{left}}){return Ok(Null);}
store(&v_percent_33,c.get(v_raw_32.get(),D(4.0))?);
store(&v_status_34,c.get(v_raw_32.get(),D(5.0))?);
if c.truth({let left=B(c.eq(v_percent_33.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_percent_33.get(),D(100.0))>0.0)}else{left}}){{

return Ok(c.obj(&[(S("percent"),Null),
(S("state"),S("Unknown"))]));
}}
store(&v_state_35,{if c.truth(B(c.eq(v_status_34.get(),D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(v_status_34.get(),D(2.0)))){S("Full")}else{{if c.truth(B(c.cmp(v_percent_33.get(),D(100.0))<0.0)){S("Discharging")}else{S("Unknown")}}}}}});
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percent_33.get(),D(100.0))<=0.0)){v_percent_33.get()}else{Null}}),
(S("state"),v_state_35.get())]));
}
Ok(U)
}
// decodeDpiSettings @ 199
fn v_decodeDpiSettings_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_37=Cell::new(U);
store(&v_raw_37,arg(args,0));
{
let v_profiles_38=Cell::new(U);
let v_activeProfile_39=Cell::new(U);
let v_liftOffDistance_40=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_raw_37.get(),S("length"))?,D(38.0))<0.0);if !c.truth(left){B(!c.eq(c.get(v_raw_37.get(),D(0.0))?,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("GET_DPI"))?))}else{left}}){return Ok(Null);}
store(&v_profiles_38,c.list(&[]));
{let v_i_42=Cell::new(U);store(&v_i_42,D(0.0));'v_loop_41: while c.truth(B(c.cmp(v_i_42.get(),D(5.0))<0.0)){c.step()?;'v_loop_41_next: {{
let v_encoded_43=Cell::new(U);
store(&v_encoded_43,D((c.int(c.get(v_raw_37.get(),c.add(D(12.0),D(c.num(v_i_42.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_raw_37.get(),c.add(D(13.0),D(c.num(v_i_42.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64));
let _=c.method(v_profiles_38.get(),S("push"),&[c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeDpi")?,U,&[v_encoded_43.get()])?])?;
}}let _={let old=v_i_42.get();let new=c.add(old,D(1.0));store(&v_i_42,new);new};}}
store(&v_activeProfile_39,c.get(v_raw_37.get(),D(4.0))?);
store(&v_liftOffDistance_40,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeLod")?,U,&[c.get(v_raw_37.get(),D(37.0))?])?);
return Ok(c.obj(&[(S("activeProfile"),{if c.truth(B(c.cmp(v_activeProfile_39.get(),D(5.0))<0.0)){v_activeProfile_39.get()}else{D(0.0)}}),
(S("enabled"),c.get(v_raw_37.get(),D(5.0))?),
(S("profiles"),v_profiles_38.get()),
(S("liftOffDistance"),v_liftOffDistance_40.get()),
(S("maxDpi"),c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"decodeDpi")?,U,&[c.get(v_raw_37.get(),D(8.0))?])?)]));
}
Ok(U)
}
// encodeSetPollingRate @ 223
fn v_encodeSetPollingRate_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_45=Cell::new(U);
store(&v_hz_45,arg(args,0));
{
let v_code_46=Cell::new(U);
let v_buf_47=Cell::new(U);
store(&v_code_46,c.method(c.load("m_hyperx_index",super::m_hyperx_index::init,"POLLING_RATE_ENCODE")?,S("get"),&[v_hz_45.get()])?);
if c.truth(B(c.eq(v_code_46.get(),U))){return Ok(Null);}
store(&v_buf_47,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_47.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SET_POLLING_RATE"))?)?};
let _={let obj=v_buf_47.get();let key=D(3.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buf_47.get();let key=D(4.0);c.set(obj,key,v_code_46.get())?};
return Ok(v_buf_47.get());
}
Ok(U)
}
// encodeSetDpi @ 238
fn v_encodeSetDpi_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_49=Cell::new(U);
let v_dpi_50=Cell::new(U);
store(&v_profile_49,arg(args,0));
store(&v_dpi_50,arg(args,1));
{
let v_encoded_51=Cell::new(U);
let v_buf_52=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"isValidDpi")?,U,&[v_dpi_50.get()])?))){return Ok(Null);}
store(&v_encoded_51,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeDpi")?,U,&[v_dpi_50.get()])?);
store(&v_buf_52,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_52.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=v_buf_52.get();let key=D(1.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_buf_52.get();let key=D(2.0);c.set(obj,key,D((c.int(v_profile_49.get())&c.int(D(31.0)))as f64))?};
let _={let obj=v_buf_52.get();let key=D(3.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_buf_52.get();let key=D(4.0);c.set(obj,key,D((c.int(v_encoded_51.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_buf_52.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(v_encoded_51.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
return Ok(v_buf_52.get());
}
Ok(U)
}
// encodeSelectProfile @ 256
fn v_encodeSelectProfile_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_54=Cell::new(U);
store(&v_profile_54,arg(args,0));
{
let v_buf_55=Cell::new(U);
store(&v_buf_55,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_55.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=v_buf_55.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_buf_55.get();let key=D(3.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buf_55.get();let key=D(4.0);c.set(obj,key,D((c.int(v_profile_54.get())&c.int(D(31.0)))as f64))?};
return Ok(v_buf_55.get());
}
Ok(U)
}
// encodeEnableProfiles @ 269
fn v_encodeEnableProfiles_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bitmask_57=Cell::new(U);
store(&v_bitmask_57,arg(args,0));
{
let v_buf_58=Cell::new(U);
store(&v_buf_58,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_58.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=v_buf_58.get();let key=D(1.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buf_58.get();let key=D(3.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buf_58.get();let key=D(4.0);c.set(obj,key,D((c.int(v_bitmask_57.get())&c.int(D(31.0)))as f64))?};
return Ok(v_buf_58.get());
}
Ok(U)
}
// encodeSetLod @ 282
fn v_encodeSetLod_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_distance_60=Cell::new(U);
store(&v_distance_60,arg(args,0));
{
let v_buf_61=Cell::new(U);
let v_mm_62=Cell::new(U);
store(&v_buf_61,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_61.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SET_DPI"))?)?};
let _={let obj=v_buf_61.get();let key=D(1.0);c.set(obj,key,D(5.0))?};
let _={let obj=v_buf_61.get();let key=D(3.0);c.set(obj,key,D(1.0))?};
store(&v_mm_62,c.call(c.load("m_hyperx_index",super::m_hyperx_index::init,"encodeLod")?,U,&[v_distance_60.get()])?);
let _={let obj=v_buf_61.get();let key=D(4.0);c.set(obj,key,v_mm_62.get())?};
let _={let obj=v_buf_61.get();let key=D(5.0);c.set(obj,key,v_mm_62.get())?};
return Ok(v_buf_61.get());
}
Ok(U)
}
// encodeSave @ 297
fn v_encodeSave_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_subcommand_64=Cell::new(U);
let v_v_65=arg(args,0);store(&v_subcommand_64,if v_v_65.undef(){D(255.0)}else{v_v_65});
{
let v_buf_66=Cell::new(U);
store(&v_buf_66,c.new_(c.global("Uint8Array"),&[D(64.0)])?);
let _={let obj=v_buf_66.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_hyperx_index",super::m_hyperx_index::init,"CMD")?,S("SAVE"))?)?};
let _={let obj=v_buf_66.get();let key=D(1.0);c.set(obj,key,v_subcommand_64.get())?};
return Ok(v_buf_66.get());
}
Ok(U)
}
// callback @ 81
fn v_callback_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_69=Cell::new(U);
let v_code_70=Cell::new(U);
let v_v_71=arg(args,0);store(&v_hz_69,c.get(v_v_71,D(0.0))?);store(&v_code_70,c.get(v_v_71,D(1.0))?);
Ok(c.list(&[v_code_70.get(),v_hz_69.get()]))
}
// callback @ 113
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_75=Cell::new(U);
let v_mm_76=Cell::new(U);
let v_v_77=arg(args,0);store(&v_name_75,c.get(v_v_77,D(0.0))?);store(&v_mm_76,c.get(v_v_77,D(1.0))?);
Ok(c.list(&[v_mm_76.get(),v_name_75.get()]))
}
