// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redgear/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redgear_index","redgearDecodeRawStatus",c.func(v_redgearDecodeRawStatus_1,false,None,&[]));
c.define("m_redgear_index","redgearDecodeStatusPayload",c.func(v_redgearDecodeStatusPayload_3,false,None,&[]));
c.define("m_redgear_index","redgearDecodeSettings",c.func(v_redgearDecodeSettings_5,false,None,&[]));
c.define("m_redgear_index","redgearEncodeDpi",c.func(v_redgearEncodeDpi_9,false,None,&[]));
c.define("m_redgear_index","redgearEncodePollingRate",c.func(v_redgearEncodePollingRate_14,false,None,&[]));
c.define("m_redgear_index","redgearEncodeVendorStaticColor",c.func(v_redgearEncodeVendorStaticColor_19,false,None,&[]));
c.define("m_redgear_index","redgearEncodeStaticColor",c.func(v_redgearEncodeStaticColor_25,false,None,&[]));
c.define("m_redgear_index","redgearDecodeStaticColor",c.func(v_redgearDecodeStaticColor_28,false,None,&[]));
c.define("m_redgear_index","REDGEAR_X13_VENDOR_ID",D(7040.0));
c.define("m_redgear_index","REDGEAR_X13_PRODUCT_ID",D(46098.0));
c.define("m_redgear_index","REDGEAR_X13_USAGE_PAGE",D(65280.0));
c.define("m_redgear_index","REDGEAR_X13_USAGE",D(1.0));
c.define("m_redgear_index","REDGEAR_X13_STATUS_REPORT_ID",D(3.0));
c.define("m_redgear_index","REDGEAR_X13_STATUS_BYTES",D(40.0));
c.define("m_redgear_index","REDGEAR_X13_SUPPORT",c.literal("{\"name\":\"Redgear X13 Pro\",\"verified\":false,\"nativeStatusReadTested\":true,\"bridgeStatusReadTested\":true,\"dpiWriteReadBackTested\":true,\"pollingWriteReadBackTested\":true,\"staticColorChannelsTested\":true,\"standardButtonWriteReadBackTested\":true,\"settingsReady\":true}")?);
c.define("m_redgear_index","REDGEAR_X13_DPI",c.list(&[D(400.0),D(800.0),D(1200.0),D(2400.0),D(3200.0),D(4000.0),D(4800.0)]));
c.define("m_redgear_index","REDGEAR_X13_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
// redgearDecodeRawStatus @ 24
fn v_redgearDecodeRawStatus_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_2=Cell::new(U);
store(&v_report_2,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_report_2.get(),S("length"))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("X13 Pro status must be "),c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?,S(" bytes including its report ID")])])?);
}}
if c.truth(B(!c.eq(c.get(v_report_2.get(),D(0.0))?,c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_REPORT_ID")?))){{

return Err(c.new_(c.global("Error"),&[S("Unexpected X13 Pro status report ID")])?);
}}
return Ok(c.obj(&[(S("payload"),c.method(v_report_2.get(),S("slice"),&[D(1.0)])?)]));
}
Ok(U)
}
// redgearDecodeStatusPayload @ 35
fn v_redgearDecodeStatusPayload_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_4=Cell::new(U);
store(&v_payload_4,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_4.get(),S("length"))?,D(c.num(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_STATUS_BYTES")?)-c.num(D(1.0)))))){{

return Err(c.new_(c.global("RangeError"),&[S("X13 Pro status payload must be 39 bytes without its report ID")])?);
}}
return Ok(c.obj(&[(S("payload"),c.method(v_payload_4.get(),S("slice"),&[])?)]));
}
Ok(U)
}
// redgearDecodeSettings @ 45
fn v_redgearDecodeSettings_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_6=Cell::new(U);
store(&v_payload_6,arg(args,0));
{
let v_dpi_7=Cell::new(U);
let v_pollingRateHz_8=Cell::new(U);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeStatusPayload")?,U,&[v_payload_6.get()])?;
store(&v_dpi_7,c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?,c.get(v_payload_6.get(),D(0.0))?)?);
store(&v_pollingRateHz_8,c.get(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_RATES")?,c.get(v_payload_6.get(),D(1.0))?)?);
if c.truth({let left=B(c.eq(v_dpi_7.get(),U));if !c.truth(left){B(c.eq(v_pollingRateHz_8.get(),U))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Unknown X13 Pro DPI/rate code")])?);}
return Ok(c.obj(&[(S("dpi"),v_dpi_7.get()),
(S("pollingRateHz"),v_pollingRateHz_8.get())]));
}
Ok(U)
}
// redgearEncodeDpi @ 54
fn v_redgearEncodeDpi_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_10=Cell::new(U);
let v_dpi_11=Cell::new(U);
store(&v_payload_10,arg(args,0));
store(&v_dpi_11,arg(args,1));
{
let v_index_12=Cell::new(U);
let v_result_13=Cell::new(U);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_10.get()])?;
store(&v_index_12,c.method(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_DPI")?,S("indexOf"),&[v_dpi_11.get()])?);
if c.truth(B(c.cmp(v_index_12.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro DPI")])?);}
store(&v_result_13,c.method(v_payload_10.get(),S("slice"),&[])?);
let _={let obj=v_result_13.get();let key=D(0.0);c.set(obj,key,v_index_12.get())?};
return Ok(v_result_13.get());
}
Ok(U)
}
// redgearEncodePollingRate @ 63
fn v_redgearEncodePollingRate_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_15=Cell::new(U);
let v_rate_16=Cell::new(U);
store(&v_payload_15,arg(args,0));
store(&v_rate_16,arg(args,1));
{
let v_index_17=Cell::new(U);
let v_result_18=Cell::new(U);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_15.get()])?;
store(&v_index_17,c.method(c.load("m_redgear_index",super::m_redgear_index::init,"REDGEAR_X13_RATES")?,S("indexOf"),&[v_rate_16.get()])?);
if c.truth(B(c.cmp(v_index_17.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("Unsupported X13 Pro polling rate")])?);}
store(&v_result_18,c.method(v_payload_15.get(),S("slice"),&[])?);
let _={let obj=v_result_18.get();let key=D(1.0);c.set(obj,key,v_index_17.get())?};
return Ok(v_result_18.get());
}
Ok(U)
}
// redgearEncodeVendorStaticColor @ 73
fn v_redgearEncodeVendorStaticColor_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_20=Cell::new(U);
let v_color_21=Cell::new(U);
store(&v_payload_20,arg(args,0));
store(&v_color_21,arg(args,1));
{
let v_result_22=Cell::new(U);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_20.get()])?;
if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[v_color_21.get()])?))){return Err(c.new_(c.global("RangeError"),&[S("Expected #rrggbb colour")])?);}
store(&v_result_22,c.method(v_payload_20.get(),S("slice"),&[])?);
let _={let obj=v_result_22.get();let key=D(2.0);c.set(obj,key,D((c.int(c.get(v_result_22.get(),D(2.0))?)&c.int(D(14.0)))as f64))?};
{let v_channel_24=Cell::new(U);store(&v_channel_24,D(0.0));'v_loop_23: while c.truth(B(c.cmp(v_channel_24.get(),D(3.0))<0.0)){c.step()?;'v_loop_23_next: {let _={let obj=v_result_22.get();let key=c.add(D(4.0),v_channel_24.get());c.set(obj,key,c.call(c.global("parseInt"),U,&[c.method(v_color_21.get(),S("slice"),&[c.add(D(1.0),D(c.num(v_channel_24.get())*c.num(D(2.0)))),c.add(D(3.0),D(c.num(v_channel_24.get())*c.num(D(2.0))))])?,D(16.0)])?)?};}let _={let old=v_channel_24.get();let new=c.add(old,D(1.0));store(&v_channel_24,new);old};}}
return Ok(v_result_22.get());
}
Ok(U)
}
// redgearEncodeStaticColor @ 86
fn v_redgearEncodeStaticColor_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_26=Cell::new(U);
let v_color_27=Cell::new(U);
store(&v_payload_26,arg(args,0));
store(&v_color_27,arg(args,1));
{

if c.truth(B(!c.truth(c.method(c.pattern("^#[0-9a-f]{6}$","i"),S("test"),&[v_color_27.get()])?))){return Err(c.new_(c.global("RangeError"),&[S("Expected #rrggbb colour")])?);}
return Ok(c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearEncodeVendorStaticColor")?,U,&[v_payload_26.get(),c.concat(&[S("#"),c.method(v_color_27.get(),S("slice"),&[D(1.0),D(3.0)])?,S(""),c.method(v_color_27.get(),S("slice"),&[D(5.0),D(7.0)])?,S(""),c.method(v_color_27.get(),S("slice"),&[D(3.0),D(5.0)])?,S("")])])?);
}
Ok(U)
}
// callback @ 93
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_32=Cell::new(U);
store(&v_byte_32,arg(args,0));
Ok(c.method(c.method(v_byte_32.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// redgearDecodeStaticColor @ 91
fn v_redgearDecodeStaticColor_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_29=Cell::new(U);
store(&v_payload_29,arg(args,0));
{
let v_color_30=Cell::new(U);
let _=c.call(c.load("m_redgear_index",super::m_redgear_index::init,"redgearDecodeSettings")?,U,&[v_payload_29.get()])?;
store(&v_color_30,c.concat(&[S("#"),c.method(c.method(c.list(&[c.get(v_payload_29.get(),D(4.0))?,c.get(v_payload_29.get(),D(6.0))?,c.get(v_payload_29.get(),D(5.0))?]),S("map"),&[c.func(v_callback_31,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
return Ok(c.obj(&[(S("mode"),{if c.truth(B(c.eq(D((c.int(c.get(v_payload_29.get(),D(2.0))?)&c.int(D(241.0)))as f64),D(0.0)))){S("Static")}else{Null}}),
(S("color"),v_color_30.get())]));
}
Ok(U)
}
