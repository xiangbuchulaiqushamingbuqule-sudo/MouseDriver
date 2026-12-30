// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// zaunkoenig/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_zaunkoenig_index","zaunkoenigDevice",c.func(v_zaunkoenigDevice_1,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigFirmwareIsSupported",c.func(v_zaunkoenigFirmwareIsSupported_4,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigDecodeVersionReport",c.func(v_zaunkoenigDecodeVersionReport_6,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigDecodeConfigWord",c.func(v_zaunkoenigDecodeConfigWord_13,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigDecodeConfigReport",c.func(v_zaunkoenigDecodeConfigReport_22,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigEncodeConfigWord",c.func(v_zaunkoenigEncodeConfigWord_27,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigBuildConfigPayload",c.func(v_zaunkoenigBuildConfigPayload_35,false,None,&[]));
c.define("m_zaunkoenig_index","zaunkoenigBuildFactoryResetPayload",c.func(v_zaunkoenigBuildFactoryResetPayload_39,false,None,&[]));
c.define("m_zaunkoenig_index","asBytes",c.func(v_asBytes_40,false,None,&[]));
c.define("m_zaunkoenig_index","ZAUNKOENIG_VENDOR_ID",D(1155.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_M3K_PRODUCT_ID",D(42082.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_M2K_PRODUCT_ID",D(41935.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_PRODUCT_IDS",c.list(&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_M3K_PRODUCT_ID")?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_M2K_PRODUCT_ID")?]));
c.define("m_zaunkoenig_index","ZAUNKOENIG_USAGE_PAGE",D(65280.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_VERSION_REPORT_ID",D(2.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_CONFIG_REPORT_ID",D(3.0));
c.define("m_zaunkoenig_index","ZAUNKOENIG_MINIMUM_FIRMWARE_MARKER",S("parawizard new v0.8"));
c.define("m_zaunkoenig_index","ZAUNKOENIG_DEVICES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_M3K_PRODUCT_ID")?,c.obj(&[(S("model"),S("M3K")),
(S("dpiStep"),D(50.0)),
(S("dpiMax"),D(20000.0)),
(S("liftOffDistancesMm"),c.list(&[D(1.0),D(2.0),D(3.0)])),
(S("verified"),B(false))])]),c.list(&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_M2K_PRODUCT_ID")?,c.obj(&[(S("model"),S("M2K")),
(S("dpiStep"),D(100.0)),
(S("dpiMax"),D(12000.0)),
(S("liftOffDistancesMm"),c.list(&[D(2.0),D(3.0)])),
(S("verified"),B(false))])])])])?);
c.define("m_zaunkoenig_index","POLLING_RATES",c.list(&[D(8000.0),D(4000.0),D(2000.0),D(1000.0)]));
Ok(U)
}
// zaunkoenigDevice @ 37
fn v_zaunkoenigDevice_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=Cell::new(U);
store(&v_productId_2,arg(args,0));
{
let v_definition_3=Cell::new(U);
store(&v_definition_3,c.method(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_DEVICES")?,S("get"),&[v_productId_2.get()])?);
if c.truth(B(!c.truth(v_definition_3.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Zaunkoenig product id 0x"),c.method(v_productId_2.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_definition_3.get());
}
Ok(U)
}
// zaunkoenigFirmwareIsSupported @ 43
fn v_zaunkoenigFirmwareIsSupported_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_5=Cell::new(U);
store(&v_version_5,arg(args,0));
{

return Ok(c.method(v_version_5.get(),S("includes"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_MINIMUM_FIRMWARE_MARKER")?])?);
}
Ok(U)
}
// zaunkoenigDecodeVersionReport @ 46
fn v_zaunkoenigDecodeVersionReport_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_7=Cell::new(U);
store(&v_source_7,arg(args,0));
{
let v_bytes_8=Cell::new(U);
let v_start_9=Cell::new(U);
let v_terminator_10=Cell::new(U);
let v_end_11=Cell::new(U);
store(&v_bytes_8,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"asBytes")?,U,&[v_source_7.get()])?);
store(&v_start_9,{if c.truth(B(c.eq(c.get(v_bytes_8.get(),D(0.0))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_VERSION_REPORT_ID")?))){D(1.0)}else{D(0.0)}});
store(&v_terminator_10,c.method(v_bytes_8.get(),S("indexOf"),&[D(0.0),v_start_9.get()])?);
store(&v_end_11,{if c.truth(B(c.cmp(v_terminator_10.get(),D(0.0))<0.0)){c.get(v_bytes_8.get(),S("length"))?}else{v_terminator_10.get()}});
return Ok(c.method(c.method(c.global("String"),S("fromCharCode"),&{let mut v_v_12=Vec::new();v_v_12.extend(c.items(c.method(v_bytes_8.get(),S("slice"),&[v_start_9.get(),v_end_11.get()])?)?);v_v_12})?,S("trim"),&[])?);
}
Ok(U)
}
// zaunkoenigDecodeConfigWord @ 53
fn v_zaunkoenigDecodeConfigWord_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_word_14=Cell::new(U);
let v_productId_15=Cell::new(U);
store(&v_word_14,arg(args,0));
store(&v_productId_15,arg(args,1));
{
let v_definition_16=Cell::new(U);
let v_value_17=Cell::new(U);
let v_pollingRateCode_18=Cell::new(U);
let v_rawLod_19=Cell::new(U);
let v_liftOffDistanceMm_20=Cell::new(U);
let v_usbSpeed_21=Cell::new(U);
store(&v_definition_16,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDevice")?,U,&[v_productId_15.get()])?);
store(&v_value_17,D((c.int(v_word_14.get())&c.int(D(65535.0)))as f64));
store(&v_pollingRateCode_18,D((c.int(D((c.int(v_value_17.get())>>(c.int(D(11.0))&31))as f64))&c.int(D(3.0)))as f64));
store(&v_rawLod_19,D((c.int(D((c.int(v_value_17.get())>>(c.int(D(9.0))&31))as f64))&c.int(D(3.0)))as f64));
store(&v_liftOffDistanceMm_20,{if c.truth(B(c.eq(c.get(v_definition_16.get(),S("model"))?,S("M2K")))){v_rawLod_19.get()}else{c.add(v_rawLod_19.get(),D(1.0))}});
if c.truth(B(!c.truth(c.method(c.get(v_definition_16.get(),S("liftOffDistancesMm"))?,S("includes"),&[v_liftOffDistanceMm_20.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Zaunkoenig "),c.get(v_definition_16.get(),S("model"))?,S(" reported unsupported lift-off code "),v_rawLod_19.get(),S(".")])])?);
}}
store(&v_usbSpeed_21,{if c.truth(D((c.int(v_value_17.get())&c.int(D(8192.0)))as f64)){S("High")}else{S("Full")}});
return Ok(c.obj(&[(S("usbSpeed"),v_usbSpeed_21.get()),
(S("pollingRateHz"),{if c.truth(B(c.eq(v_usbSpeed_21.get(),S("Full")))){D(1000.0)}else{c.get(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"POLLING_RATES")?,v_pollingRateCode_18.get())?}}),
(S("pollingRateCode"),v_pollingRateCode_18.get()),
(S("liftOffDistanceMm"),v_liftOffDistanceMm_20.get()),
(S("angleSnapping"),c.call(c.global("Boolean"),U,&[D((c.int(v_value_17.get())&c.int(D(16384.0)))as f64)])?),
(S("primaryButton"),{if c.truth(D((c.int(v_value_17.get())&c.int(D(32768.0)))as f64)){S("Right")}else{S("Left")}}),
(S("dpi"),D(c.num(c.add(D((c.int(v_value_17.get())&c.int(D(511.0)))as f64),D(1.0)))*c.num(c.get(v_definition_16.get(),S("dpiStep"))?)))]));
}
Ok(U)
}
// zaunkoenigDecodeConfigReport @ 73
fn v_zaunkoenigDecodeConfigReport_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_23=Cell::new(U);
let v_productId_24=Cell::new(U);
store(&v_source_23,arg(args,0));
store(&v_productId_24,arg(args,1));
{
let v_bytes_25=Cell::new(U);
let v_start_26=Cell::new(U);
store(&v_bytes_25,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"asBytes")?,U,&[v_source_23.get()])?);
store(&v_start_26,{if c.truth(B(c.eq(c.get(v_bytes_25.get(),D(0.0))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_CONFIG_REPORT_ID")?))){D(1.0)}else{D(0.0)}});
if c.truth(B(c.cmp(D(c.num(c.get(v_bytes_25.get(),S("length"))?)-c.num(v_start_26.get())),D(2.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Zaunkoenig configuration report is shorter than two bytes.")])?);}
return Ok(c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDecodeConfigWord")?,U,&[D((c.int(c.get(v_bytes_25.get(),v_start_26.get())?)|c.int(D((c.int(c.get(v_bytes_25.get(),c.add(v_start_26.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64),v_productId_24.get()])?);
}
Ok(U)
}
// zaunkoenigEncodeConfigWord @ 80
fn v_zaunkoenigEncodeConfigWord_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_28=Cell::new(U);
let v_productId_29=Cell::new(U);
store(&v_config_28,arg(args,0));
store(&v_productId_29,arg(args,1));
{
let v_definition_30=Cell::new(U);
let v_selectedPollingRateCode_31=Cell::new(U);
let v_pollingRateCode_32=Cell::new(U);
let v_rawLod_33=Cell::new(U);
let v_word_34=Cell::new(U);
store(&v_definition_30,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDevice")?,U,&[v_productId_29.get()])?);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_config_28.get(),S("dpi"))?])?));if !c.truth(left){B(c.cmp(c.get(v_config_28.get(),S("dpi"))?,c.get(v_definition_30.get(),S("dpiStep"))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_config_28.get(),S("dpi"))?,c.get(v_definition_30.get(),S("dpiMax"))?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(c.get(v_config_28.get(),S("dpi"))?)%c.num(c.get(v_definition_30.get(),S("dpiStep"))?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Zaunkoenig "),c.get(v_definition_30.get(),S("model"))?,S(" DPI must be "),c.get(v_definition_30.get(),S("dpiStep"))?,S("–"),c.get(v_definition_30.get(),S("dpiMax"))?,S(" in "),c.get(v_definition_30.get(),S("dpiStep"))?,S(" DPI steps.")])])?);
}}
if c.truth(B(!c.truth(c.method(c.get(v_definition_30.get(),S("liftOffDistancesMm"))?,S("includes"),&[c.get(v_config_28.get(),S("liftOffDistanceMm"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Zaunkoenig "),c.get(v_definition_30.get(),S("model"))?,S(" lift-off distance must be "),c.method(c.get(v_definition_30.get(),S("liftOffDistancesMm"))?,S("join"),&[S(" or ")])?,S(" mm.")])])?);
}}
store(&v_selectedPollingRateCode_31,c.method(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"POLLING_RATES")?,S("indexOf"),&[c.get(v_config_28.get(),S("pollingRateHz"))?])?);
if c.truth(B(c.cmp(v_selectedPollingRateCode_31.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Zaunkoenig polling rate must be 1000, 2000, 4000, or 8000 Hz.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_config_28.get(),S("pollingRateCode"))?])?));if !c.truth(left){B(c.cmp(c.get(v_config_28.get(),S("pollingRateCode"))?,D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_config_28.get(),S("pollingRateCode"))?,D(3.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Zaunkoenig polling-rate code must be an integer from 0 to 3.")])?);
}}
if c.truth({let left=B(c.eq(c.get(v_config_28.get(),S("usbSpeed"))?,S("Full")));if c.truth(left){B(!c.eq(c.get(v_config_28.get(),S("pollingRateHz"))?,D(1000.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("USB Full-speed supports only 1000 Hz polling.")])?);
}}
store(&v_pollingRateCode_32,{if c.truth(B(c.eq(c.get(v_config_28.get(),S("usbSpeed"))?,S("Full")))){c.get(v_config_28.get(),S("pollingRateCode"))?}else{v_selectedPollingRateCode_31.get()}});
store(&v_rawLod_33,{if c.truth(B(c.eq(c.get(v_definition_30.get(),S("model"))?,S("M2K")))){c.get(v_config_28.get(),S("liftOffDistanceMm"))?}else{D(c.num(c.get(v_config_28.get(),S("liftOffDistanceMm"))?)-c.num(D(1.0)))}});
store(&v_word_34,D((c.int(D(c.num(D(c.num(c.get(v_config_28.get(),S("dpi"))?)/c.num(c.get(v_definition_30.get(),S("dpiStep"))?)))-c.num(D(1.0))))&c.int(D(511.0)))as f64));
let _={let old=v_word_34.get();let new=D((c.int(old)|c.int(D((c.int(D((c.int(v_rawLod_33.get())&c.int(D(3.0)))as f64))<<(c.int(D(9.0))&31))as f64)))as f64);store(&v_word_34,new);new};
let _={let old=v_word_34.get();let new=D((c.int(old)|c.int(D((c.int(D((c.int(v_pollingRateCode_32.get())&c.int(D(3.0)))as f64))<<(c.int(D(11.0))&31))as f64)))as f64);store(&v_word_34,new);new};
if c.truth(B(c.eq(c.get(v_config_28.get(),S("usbSpeed"))?,S("High")))){let _={let old=v_word_34.get();let new=D((c.int(old)|c.int(D(8192.0)))as f64);store(&v_word_34,new);new};}
if c.truth(c.get(v_config_28.get(),S("angleSnapping"))?){let _={let old=v_word_34.get();let new=D((c.int(old)|c.int(D(16384.0)))as f64);store(&v_word_34,new);new};}
if c.truth(B(c.eq(c.get(v_config_28.get(),S("primaryButton"))?,S("Right")))){let _={let old=v_word_34.get();let new=D((c.int(old)|c.int(D(32768.0)))as f64);store(&v_word_34,new);new};}
return Ok(D((c.int(v_word_34.get())&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// zaunkoenigBuildConfigPayload @ 114
fn v_zaunkoenigBuildConfigPayload_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_36=Cell::new(U);
let v_productId_37=Cell::new(U);
store(&v_config_36,arg(args,0));
store(&v_productId_37,arg(args,1));
{
let v_word_38=Cell::new(U);
store(&v_word_38,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigEncodeConfigWord")?,U,&[v_config_36.get(),v_productId_37.get()])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D((c.int(v_word_38.get())&c.int(D(255.0)))as f64),D((c.int(v_word_38.get())>>(c.int(D(8.0))&31))as f64),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// zaunkoenigBuildFactoryResetPayload @ 119
fn v_zaunkoenigBuildFactoryResetPayload_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[D(0.0),D(0.0),D(255.0),D(255.0)])])?);
}
Ok(U)
}
// asBytes @ 122
fn v_asBytes_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_source_41=Cell::new(U);
store(&v_source_41,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(v_source_41.get(),c.global("Uint8Array")))){v_source_41.get()}else{c.new_(c.global("Uint8Array"),&[c.get(v_source_41.get(),S("buffer"))?,c.get(v_source_41.get(),S("byteOffset"))?,c.get(v_source_41.get(),S("byteLength"))?])?}});
}
Ok(U)
}
