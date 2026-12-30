// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// pulsar/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_pulsar_index","pulsarPacketChecksum",c.func(v_pulsarPacketChecksum_1,false,None,&[]));
c.define("m_pulsar_index","pulsarDataChecksum",c.func(v_pulsarDataChecksum_6,false,None,&[]));
c.define("m_pulsar_index","pulsarDecodePollingRate",c.func(v_pulsarDecodePollingRate_11,false,None,&[]));
c.define("m_pulsar_index","pulsarEncodePollingRate",c.func(v_pulsarEncodePollingRate_13,false,None,&[]));
c.define("m_pulsar_index","pulsarDecodeDpi",c.func(v_pulsarDecodeDpi_16,false,None,&[]));
c.define("m_pulsar_index","pulsarEncodeDpi",c.func(v_pulsarEncodeDpi_24,false,None,&[]));
c.define("m_pulsar_index","pulsarDpiOptions",c.func(v_pulsarDpiOptions_30,false,None,&[]));
c.define("m_pulsar_index","pulsarVgnDecodeDpi",c.func(v_pulsarVgnDecodeDpi_38,false,None,&[]));
c.define("m_pulsar_index","pulsarVgnEncodeDpi",c.func(v_pulsarVgnEncodeDpi_44,false,None,&[]));
c.define("m_pulsar_index","pulsarVgnDpiOptions",c.func(v_pulsarVgnDpiOptions_50,false,None,&[]));
c.define("m_pulsar_index","readUint16LE",c.func(v_readUint16LE_54,false,None,&[]));
c.define("m_pulsar_index","pulsarXs1Checksum",c.func(v_pulsarXs1Checksum_57,false,None,&[]));
c.define("m_pulsar_index","pulsarXs1EncodeRequest",c.func(v_pulsarXs1EncodeRequest_62,false,None,&[]));
c.define("m_pulsar_index","pulsarXs1DpiOptions",c.func(v_pulsarXs1DpiOptions_68,false,None,&[]));
c.define("m_pulsar_index","pulsarXs1DecodePollingRate",c.func(v_pulsarXs1DecodePollingRate_72,false,None,&[]));
c.define("m_pulsar_index","readUint32LE",c.func(v_readUint32LE_74,false,None,&[]));
c.define("m_pulsar_index","uint32LE",c.func(v_uint32LE_77,false,None,&[]));
c.define("m_pulsar_index","PULSAR_VENDOR_ID",D(14096.0));
c.define("m_pulsar_index","PULSAR_CONFIG_REPORT_ID",D(8.0));
c.define("m_pulsar_index","PULSAR_CONFIG_PACKET_LENGTH",D(16.0));
c.define("m_pulsar_index","PULSAR_COMMAND",c.obj(&[(S("encryptionData"),D(1.0)),
(S("deviceOnline"),D(3.0)),
(S("batteryLevel"),D(4.0)),
(S("writeFlashData"),D(7.0)),
(S("readFlashData"),D(8.0)),
(S("getCurrentConfig"),D(14.0)),
(S("readVersionId"),D(18.0)),
(S("setDongleRgb"),D(20.0)),
(S("getDongleRgb"),D(21.0)),
(S("getDongleVersion"),D(29.0)),
(S("getRssi"),D(43.0))]));
c.define("m_pulsar_index","PULSAR_FLASH",c.obj(&[(S("reportRate"),D(0.0)),
(S("currentDpi"),D(4.0)),
(S("liftOffDistance"),D(10.0)),
(S("dpiValues"),D(12.0)),
(S("debounceTime"),D(169.0)),
(S("motionSync"),D(171.0)),
(S("sleepTime"),D(173.0)),
(S("angleSnapping"),D(175.0)),
(S("rippleControl"),D(177.0)),
(S("lightsOffWhileMoving"),D(179.0)),
(S("performanceState"),D(181.0)),
(S("performanceTime"),D(183.0))]));
c.define("m_pulsar_index","PULSAR_PRO_WIRED_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(29697.0)])])?);
c.define("m_pulsar_index","PULSAR_PRO_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&{let mut v_v_79=Vec::new();v_v_79.push(D(21509.0));v_v_79.extend(c.items(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_PRO_WIRED_PRODUCT_IDS")?)?);v_v_79})])?);
c.define("m_pulsar_index","PULSAR_PRO_REPORT_ID",D(0.0));
c.define("m_pulsar_index","PULSAR_PRO_REPORT_LENGTH",D(64.0));
c.define("m_pulsar_index","PULSAR_PRO_COMMAND",c.literal("{\"dongleVersion\":160,\"rssi\":164,\"dpi\":177,\"polling\":178,\"lod\":179,\"battery\":180,\"motionSync\":181,\"ripple\":182,\"angleSnap\":183,\"angleTune\":184,\"wheelAcceleration\":185,\"lowBattery\":190,\"mouseVersion\":191,\"remoteLed\":192,\"dpiLed\":193,\"powerSaving\":194,\"saveAllow\":195,\"turboMode\":196,\"debounce\":197,\"profile\":198}")?);
c.define("m_pulsar_index","PULSAR_XS1_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(13316.0),D(13321.0),D(13328.0),D(21506.0),D(21507.0),D(21510.0)])])?);
c.define("m_pulsar_index","PULSAR_XS1_WIRELESS_PRODUCT_IDS",c.new_(c.global("Set"),&[c.list(&[D(21506.0),D(21507.0),D(21510.0)])])?);
c.define("m_pulsar_index","PULSAR_XS1_FEATURE_REPORT_ID",D(0.0));
c.define("m_pulsar_index","PULSAR_XS1_PACKET_LENGTH",D(64.0));
c.define("m_pulsar_index","PULSAR_XS1_DPI_MIN",D(50.0));
c.define("m_pulsar_index","PULSAR_XS1_DPI_MAX",D(26000.0));
c.define("m_pulsar_index","PULSAR_XS1_DPI_STEP",D(50.0));
c.define("m_pulsar_index","PULSAR_XS1_DEBOUNCE_MAX_MS",D(15.0));
c.define("m_pulsar_index","PULSAR_XS1_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_pulsar_index","PULSAR_XS1_POLLING_QUERY_RATES",c.obj(&[(S("240"),D(125.0)),
(S("120"),D(250.0)),
(S("60"),D(500.0)),
(S("30"),D(1000.0)),
(S("15"),D(2000.0)),
(S("8"),D(4000.0)),
(S("4"),D(8000.0))]));
Ok(U)
}
// pulsarPacketChecksum @ 32
fn v_pulsarPacketChecksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_2=Cell::new(U);
store(&v_packet_2,arg(args,0));
{
let v_sum_3=Cell::new(U);
store(&v_sum_3,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_CONFIG_REPORT_ID")?);
{let v_index_5=Cell::new(U);store(&v_index_5,D(0.0));'v_loop_4: while c.truth(B(c.cmp(v_index_5.get(),D(c.num(c.get(v_packet_2.get(),S("length"))?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_4_next: {let _={let old=v_sum_3.get();let new=c.add(old,{let left=c.get(v_packet_2.get(),v_index_5.get())?;if left.nil(){D(0.0)}else{left}});store(&v_sum_3,new);new};}let _={let old=v_index_5.get();let new=c.add(old,D(1.0));store(&v_index_5,new);new};}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_3.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// pulsarDataChecksum @ 38
fn v_pulsarDataChecksum_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_7=Cell::new(U);
store(&v_data_7,arg(args,0));
{
let v_sum_8=Cell::new(U);
store(&v_sum_8,D(0.0));
{'v_loop_9: for elem in c.items(v_data_7.get())?{c.step()?;let v_value_10=Cell::new(U);store(&v_value_10,elem);'v_loop_9_next: {let _={let old=v_sum_8.get();let new=c.add(old,v_value_10.get());store(&v_sum_8,new);new};}}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(D((c.int(v_sum_8.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// pulsarDecodePollingRate @ 44
fn v_pulsarDecodePollingRate_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_encoded_12=Cell::new(U);
store(&v_encoded_12,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_encoded_12.get(),D(16.0))>=0.0)){D(c.num(D(c.num(v_encoded_12.get())/c.num(D(16.0))))*c.num(D(2000.0)))}else{D(c.num(D(1000.0))/c.num(v_encoded_12.get()))}});
}
Ok(U)
}
// pulsarEncodePollingRate @ 47
fn v_pulsarEncodePollingRate_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_14=Cell::new(U);
store(&v_rate_14,arg(args,0));
{
let v_encoded_15=Cell::new(U);
store(&v_encoded_15,{if c.truth(B(c.cmp(v_rate_14.get(),D(1000.0))<=0.0)){D(c.num(D(1000.0))/c.num(v_rate_14.get()))}else{D(c.num(D(c.num(v_rate_14.get())/c.num(D(2000.0))))*c.num(D(16.0)))}});
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_encoded_15.get()])?));if !c.truth(left){B(!c.truth(c.method(c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]),S("includes"),&[v_rate_14.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Unsupported Pulsar polling rate.")])?);
}}
return Ok(v_encoded_15.get());
}
Ok(U)
}
// pulsarDecodeDpi @ 60
fn v_pulsarDecodeDpi_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_17=Cell::new(U);
store(&v_data_17,arg(args,0));
{
let v_low_18=Cell::new(U);
let v_duplicate_19=Cell::new(U);
let v_flags_20=Cell::new(U);
let v_checksum_21=Cell::new(U);
let v_raw_22=Cell::new(U);
let v_dpi_23=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_17.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_low_18,{let left=c.get(v_data_17.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_duplicate_19,{let left=c.get(v_data_17.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_flags_20,{let left=c.get(v_data_17.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_checksum_21,{let left=c.get(v_data_17.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.eq(v_low_18.get(),v_duplicate_19.get()));if !c.truth(left){B(!c.eq(D((c.int(c.add(c.add(c.add(v_low_18.get(),v_duplicate_19.get()),v_flags_20.get()),v_checksum_21.get()))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){return Ok(Null);}
store(&v_raw_22,c.add(v_low_18.get(),D((c.int(D((c.int(D((c.int(v_flags_20.get())&c.int(D(12.0)))as f64))>>(c.int(D(2.0))&31))as f64))<<(c.int(D(8.0))&31))as f64)));
store(&v_dpi_23,D(c.num(c.add(v_raw_22.get(),D(1.0)))*c.num(D(10.0))));
if c.truth(B(!c.eq(D((c.int(v_flags_20.get())&c.int(D(2.0)))as f64),D(0.0)))){let _={store(&v_dpi_23,c.add(D(c.num(v_dpi_23.get())*c.num(D(5.0))),D(10000.0)))};}
if c.truth(B(!c.eq(D((c.int(v_flags_20.get())&c.int(D(1.0)))as f64),D(0.0)))){let _={let old=v_dpi_23.get();let new=D(c.num(old)*c.num(D(2.0)));store(&v_dpi_23,new);new};}
return Ok(v_dpi_23.get());
}
Ok(U)
}
// pulsarEncodeDpi @ 77
fn v_pulsarEncodeDpi_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_25=Cell::new(U);
store(&v_dpi_25,arg(args,0));
{
let v_raw_26=Cell::new(U);
let v_dpiEx_27=Cell::new(U);
let v_high_28=Cell::new(U);
let v_result_29=Cell::new(U);
store(&v_raw_26,U);
store(&v_dpiEx_27,U);
if c.truth(B(c.cmp(v_dpi_25.get(),D(30100.0))>=0.0)){{

let _={store(&v_raw_26,D(c.num(D(c.num(D(c.num(v_dpi_25.get())/c.num(D(2.0))))-c.num(D(10050.0))))/c.num(D(50.0))))};
let _={store(&v_dpiEx_27,D(51.0))};
}}else{if c.truth(B(c.cmp(v_dpi_25.get(),D(10050.0))>=0.0)){{

let _={store(&v_raw_26,D(c.num(D(c.num(v_dpi_25.get())-c.num(D(10050.0))))/c.num(D(50.0))))};
let _={store(&v_dpiEx_27,D(34.0))};
}}else{{

let _={store(&v_raw_26,D(c.num(D(c.num(v_dpi_25.get())/c.num(D(10.0))))-c.num(D(1.0))))};
let _={store(&v_dpiEx_27,D(0.0))};
}}}
store(&v_high_28,D((c.int(v_raw_26.get())>>(c.int(D(8.0))&31))as f64));
store(&v_result_29,c.new_(c.global("Uint8Array"),&[D(4.0)])?);
let _={let obj=v_result_29.get();let key=D(0.0);c.set(obj,key,v_raw_26.get())?};
let _={let obj=v_result_29.get();let key=D(1.0);c.set(obj,key,v_raw_26.get())?};
let _={let obj=v_result_29.get();let key=D(2.0);c.set(obj,key,D((c.int(D((c.int(D((c.int(D((c.int(v_high_28.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_28.get())<<(c.int(D(6.0))&31))as f64)))as f64))|c.int(v_dpiEx_27.get()))as f64))|c.int(D((c.int(v_dpiEx_27.get())<<(c.int(D(4.0))&31))as f64)))as f64))?};
let _={let obj=v_result_29.get();let key=D(3.0);c.set(obj,key,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarDataChecksum")?,U,&[c.method(v_result_29.get(),S("slice"),&[D(0.0),D(3.0)])?])?)?};
return Ok(v_result_29.get());
}
Ok(U)
}
// pulsarDpiOptions @ 100
fn v_pulsarDpiOptions_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_31=Cell::new(U);
store(&v_options_31,c.list(&[]));
{let v_dpi_33=Cell::new(U);store(&v_dpi_33,D(10.0));'v_loop_32: while c.truth(B(c.cmp(v_dpi_33.get(),D(10000.0))<=0.0)){c.step()?;'v_loop_32_next: {let _=c.method(v_options_31.get(),S("push"),&[v_dpi_33.get()])?;}let _={let old=v_dpi_33.get();let new=c.add(old,D(10.0));store(&v_dpi_33,new);new};}}
{let v_dpi_35=Cell::new(U);store(&v_dpi_35,D(10050.0));'v_loop_34: while c.truth(B(c.cmp(v_dpi_35.get(),D(30000.0))<=0.0)){c.step()?;'v_loop_34_next: {let _=c.method(v_options_31.get(),S("push"),&[v_dpi_35.get()])?;}let _={let old=v_dpi_35.get();let new=c.add(old,D(50.0));store(&v_dpi_35,new);new};}}
{let v_dpi_37=Cell::new(U);store(&v_dpi_37,D(30100.0));'v_loop_36: while c.truth(B(c.cmp(v_dpi_37.get(),D(32000.0))<=0.0)){c.step()?;'v_loop_36_next: {let _=c.method(v_options_31.get(),S("push"),&[v_dpi_37.get()])?;}let _={let old=v_dpi_37.get();let new=c.add(old,D(100.0));store(&v_dpi_37,new);new};}}
return Ok(v_options_31.get());
}
Ok(U)
}
// pulsarVgnDecodeDpi @ 115
fn v_pulsarVgnDecodeDpi_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_39=Cell::new(U);
store(&v_data_39,arg(args,0));
{
let v_low_40=Cell::new(U);
let v_duplicate_41=Cell::new(U);
let v_flags_42=Cell::new(U);
let v_checksum_43=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_39.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_low_40,{let left=c.get(v_data_39.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_duplicate_41,{let left=c.get(v_data_39.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_flags_42,{let left=c.get(v_data_39.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_checksum_43,{let left=c.get(v_data_39.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.eq(v_low_40.get(),v_duplicate_41.get()));if !c.truth(left){B(!c.eq(D((c.int(c.add(c.add(c.add(v_low_40.get(),v_duplicate_41.get()),v_flags_42.get()),v_checksum_43.get()))&c.int(D(255.0)))as f64),D(85.0)))}else{left}}){return Ok(Null);}
return Ok(D(c.num(c.add(c.add(D((c.int(D((c.int(D((c.int(v_flags_42.get())>>(c.int(D(2.0))&31))as f64))&c.int(D(3.0)))as f64))<<(c.int(D(8.0))&31))as f64),v_low_40.get()),D(1.0)))*c.num(D(50.0))));
}
Ok(U)
}
// pulsarVgnEncodeDpi @ 126
fn v_pulsarVgnEncodeDpi_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_45=Cell::new(U);
store(&v_dpi_45,arg(args,0));
{
let v_encoded_46=Cell::new(U);
let v_low_47=Cell::new(U);
let v_high_48=Cell::new(U);
let v_flags_49=Cell::new(U);
if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_45.get()])?));if !c.truth(left){B(c.cmp(v_dpi_45.get(),D(50.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_45.get(),D(26000.0))>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_45.get())%c.num(D(50.0))),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Pulsar DPI must be 50–26,000 in 50 DPI steps.")])?);
}}
store(&v_encoded_46,D(c.num(D(c.num(v_dpi_45.get())/c.num(D(50.0))))-c.num(D(1.0))));
store(&v_low_47,D((c.int(v_encoded_46.get())&c.int(D(255.0)))as f64));
store(&v_high_48,D((c.int(D((c.int(v_encoded_46.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(3.0)))as f64));
store(&v_flags_49,D((c.int(D((c.int(v_high_48.get())<<(c.int(D(2.0))&31))as f64))|c.int(D((c.int(v_high_48.get())<<(c.int(D(6.0))&31))as f64)))as f64));
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_low_47.get(),v_low_47.get(),v_flags_49.get(),D((c.int(D(c.num(D(c.num(D(c.num(D(85.0))-c.num(v_low_47.get())))-c.num(v_low_47.get())))-c.num(v_flags_49.get())))&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// pulsarVgnDpiOptions @ 136
fn v_pulsarVgnDpiOptions_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_51=Cell::new(U);
store(&v_options_51,c.list(&[]));
{let v_dpi_53=Cell::new(U);store(&v_dpi_53,D(50.0));'v_loop_52: while c.truth(B(c.cmp(v_dpi_53.get(),D(26000.0))<=0.0)){c.step()?;'v_loop_52_next: {let _=c.method(v_options_51.get(),S("push"),&[v_dpi_53.get()])?;}let _={let old=v_dpi_53.get();let new=c.add(old,D(50.0));store(&v_dpi_53,new);new};}}
return Ok(v_options_51.get());
}
Ok(U)
}
// readUint16LE @ 142
fn v_readUint16LE_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_55=Cell::new(U);
let v_offset_56=Cell::new(U);
store(&v_data_55,arg(args,0));
store(&v_offset_56,arg(args,1));
{

return Ok(D((c.int({let left=c.get(v_data_55.get(),v_offset_56.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_data_55.get(),c.add(v_offset_56.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// pulsarXs1Checksum @ 157
fn v_pulsarXs1Checksum_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_58=Cell::new(U);
store(&v_packet_58,arg(args,0));
{
let v_sum_59=Cell::new(U);
store(&v_sum_59,D(0.0));
{let v_index_61=Cell::new(U);store(&v_index_61,D(0.0));'v_loop_60: while c.truth(B(c.cmp(v_index_61.get(),D(c.num(c.get(v_packet_58.get(),S("length"))?)-c.num(D(2.0))))<0.0)){c.step()?;'v_loop_60_next: {let _={let old=v_sum_59.get();let new=c.add(old,{let left=c.get(v_packet_58.get(),v_index_61.get())?;if left.nil(){D(0.0)}else{left}});store(&v_sum_59,new);new};}let _={let old=v_index_61.get();let new=c.add(old,D(1.0));store(&v_index_61,new);new};}}
return Ok(D((c.int(v_sum_59.get())&c.int(D(65535.0)))as f64));
}
Ok(U)
}
// pulsarXs1EncodeRequest @ 163
fn v_pulsarXs1EncodeRequest_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_63=Cell::new(U);
store(&v_command_63,arg(args,0));
{
let v_packet_64=Cell::new(U);
let v_checksum_65=Cell::new(U);
store(&v_packet_64,c.new_(c.global("Uint8Array"),&[c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_PACKET_LENGTH")?])?);
let _={let obj=v_packet_64.get();let key=D(0.0);c.set(obj,key,D(0.0))?};
{let v_index_67=Cell::new(U);store(&v_index_67,D(0.0));'v_loop_66: while c.truth(B(c.cmp(v_index_67.get(),c.get(v_command_63.get(),S("length"))?)<0.0)){c.step()?;'v_loop_66_next: {let _={let obj=v_packet_64.get();let key=c.add(v_index_67.get(),D(1.0));c.set(obj,key,{let left=c.get(v_command_63.get(),v_index_67.get())?;if left.nil(){D(0.0)}else{left}})?};}let _={let old=v_index_67.get();let new=c.add(old,D(1.0));store(&v_index_67,new);new};}}
store(&v_checksum_65,c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarXs1Checksum")?,U,&[v_packet_64.get()])?);
let _={let obj=v_packet_64.get();let key=D(62.0);c.set(obj,key,D((c.int(v_checksum_65.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_packet_64.get();let key=D(63.0);c.set(obj,key,D((c.int(v_checksum_65.get())>>(c.int(D(8.0))&31))as f64))?};
return Ok(v_packet_64.get());
}
Ok(U)
}
// pulsarXs1DpiOptions @ 173
fn v_pulsarXs1DpiOptions_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_69=Cell::new(U);
store(&v_options_69,c.list(&[]));
{let v_dpi_71=Cell::new(U);store(&v_dpi_71,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_DPI_MIN")?);'v_loop_70: while c.truth(B(c.cmp(v_dpi_71.get(),c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_70_next: {let _=c.method(v_options_69.get(),S("push"),&[v_dpi_71.get()])?;}let _={let old=v_dpi_71.get();let new=c.add(old,c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_DPI_STEP")?);store(&v_dpi_71,new);new};}}
return Ok(v_options_69.get());
}
Ok(U)
}
// pulsarXs1DecodePollingRate @ 179
fn v_pulsarXs1DecodePollingRate_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_73=Cell::new(U);
store(&v_value_73,arg(args,0));
{

return Ok({let left=c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_XS1_POLLING_QUERY_RATES")?,v_value_73.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// readUint32LE @ 185
fn v_readUint32LE_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_75=Cell::new(U);
let v_offset_76=Cell::new(U);
store(&v_data_75,arg(args,0));
store(&v_offset_76,arg(args,1));
{

return Ok(D(((c.int(D((c.int(D((c.int(D((c.int({let left=c.get(v_data_75.get(),v_offset_76.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_data_75.get(),c.add(v_offset_76.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int({let left=c.get(v_data_75.get(),c.add(v_offset_76.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int({let left=c.get(v_data_75.get(),c.add(v_offset_76.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// uint32LE @ 188
fn v_uint32LE_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_78=Cell::new(U);
store(&v_value_78,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.list(&[v_value_78.get(),D(((c.int(v_value_78.get())as u32)>>(c.int(D(8.0))&31))as f64),D(((c.int(v_value_78.get())as u32)>>(c.int(D(16.0))&31))as f64),D(((c.int(v_value_78.get())as u32)>>(c.int(D(24.0))&31))as f64)])])?);
}
Ok(U)
}
