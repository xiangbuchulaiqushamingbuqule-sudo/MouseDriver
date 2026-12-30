// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// compx/x11-dpi.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_compx_x11_dpi","nearestX11Dpi",c.func(v_nearestX11Dpi_1,false,None,&[]));
c.define("m_compx_x11_dpi","encodeX11DpiByte",c.func(v_encodeX11DpiByte_8,false,None,&[]));
c.define("m_compx_x11_dpi","reverseRange",c.func(v_reverseRange_12,false,None,&[]));
c.define("m_compx_x11_dpi","checksum",c.func(v_checksum_20,false,None,&[]));
c.define("m_compx_x11_dpi","buildX11DpiReport",c.func(v_buildX11DpiReport_25,false,None,&[]));
c.define("m_compx_x11_dpi","decodeX11DpiReport",c.func(v_decodeX11DpiReport_38,false,None,&[]));
c.define("m_compx_x11_dpi","X11_DPI_REPORT_ID",D(4.0));
c.define("m_compx_x11_dpi","X11_DPI_STAGE_COUNT",D(6.0));
c.define("m_compx_x11_dpi","X11_DPI_MIN",D(50.0));
c.define("m_compx_x11_dpi","X11_DPI_MAX",D(22000.0));
c.define("m_compx_x11_dpi","X11_DPI_STEP",D(50.0));
c.define("m_compx_x11_dpi","X11_DPI_DEFAULT_ACTIVE",D(2.0));
c.define("m_compx_x11_dpi","X11_DPI_DEFAULT_STAGES",c.list(&[D(800.0),D(1600.0),D(2400.0),D(3200.0),D(5000.0),D(22000.0)]));
c.define("m_compx_x11_dpi","X11_DPI_STEP_MAP",c.literal("{\"50\":1,\"100\":2,\"150\":3,\"200\":4,\"250\":5,\"300\":6,\"350\":8,\"400\":9,\"450\":10,\"500\":11,\"550\":12,\"600\":14,\"650\":15,\"700\":16,\"750\":17,\"800\":18,\"850\":19,\"900\":21,\"950\":22,\"1000\":23,\"1050\":24,\"1100\":25,\"1150\":27,\"1200\":28,\"1250\":29,\"1300\":30,\"1350\":31,\"1400\":32,\"1450\":34,\"1500\":35,\"1550\":36,\"1600\":37,\"1650\":38,\"1700\":39,\"1750\":41,\"1800\":42,\"1850\":43,\"1900\":44,\"1950\":45,\"2000\":47,\"2050\":48,\"2100\":49,\"2150\":50,\"2200\":51,\"2250\":52,\"2300\":54,\"2350\":55,\"2400\":56,\"2450\":57,\"2500\":58,\"2550\":59,\"2600\":61,\"2650\":62,\"2700\":63,\"2750\":64,\"2800\":65,\"2850\":67,\"2900\":68,\"2950\":69,\"3000\":70,\"3050\":71,\"3100\":72,\"3150\":74,\"3200\":75,\"3250\":76,\"3300\":77,\"3350\":78,\"3400\":79,\"3450\":81,\"3500\":82,\"3550\":83,\"3600\":84,\"3650\":85,\"3700\":87,\"3750\":88,\"3800\":89,\"3850\":90,\"3900\":91,\"3950\":92,\"4000\":94,\"4050\":95,\"4100\":96,\"4150\":97,\"4200\":98,\"4250\":99,\"4300\":101,\"4350\":102,\"4400\":103,\"4450\":104,\"4500\":105,\"4550\":107,\"4600\":108,\"4650\":109,\"4700\":110,\"4750\":111,\"4800\":112,\"4850\":114,\"4900\":115,\"4950\":116,\"5000\":117,\"5050\":118,\"5100\":119,\"5150\":121,\"5200\":122,\"5250\":123,\"5300\":124,\"5350\":125,\"5400\":127,\"5450\":128,\"5500\":129,\"5550\":130,\"5600\":131,\"5650\":132,\"5700\":134,\"5750\":135,\"5800\":136,\"5850\":137,\"5900\":138,\"5950\":139,\"6000\":141,\"6050\":142,\"6100\":143,\"6150\":144,\"6200\":145,\"6250\":147,\"6300\":148,\"6350\":149,\"6400\":150,\"6450\":151,\"6500\":152,\"6550\":154,\"6600\":155,\"6650\":156,\"6700\":157,\"6750\":158,\"6800\":159,\"6850\":161,\"6900\":162,\"6950\":163,\"7000\":164,\"7050\":165,\"7100\":167,\"7150\":168,\"7200\":169,\"7250\":170,\"7300\":171,\"7350\":172,\"7400\":174,\"7450\":175,\"7500\":176,\"7550\":177,\"7600\":178,\"7650\":179,\"7700\":181,\"7750\":182,\"7800\":183,\"7850\":184,\"7900\":185,\"7950\":187,\"8000\":188,\"8050\":189,\"8100\":190,\"8150\":191,\"8200\":192,\"8250\":194,\"8300\":195,\"8350\":196,\"8400\":197,\"8450\":198,\"8500\":199,\"8550\":201,\"8600\":202,\"8650\":203,\"8700\":204,\"8750\":205,\"8800\":207,\"8850\":208,\"8900\":209,\"8950\":210,\"9000\":211,\"9050\":212,\"9100\":214,\"9150\":215,\"9200\":216,\"9250\":217,\"9300\":218,\"9350\":219,\"9400\":221,\"9450\":222,\"9500\":223,\"9550\":224,\"9600\":225,\"9650\":227,\"9700\":228,\"9750\":229,\"9800\":230,\"9850\":231,\"9900\":232,\"9950\":234,\"10000\":235,\"10100\":118,\"10200\":119,\"10300\":121,\"10400\":122,\"10500\":123,\"10600\":124,\"10700\":125,\"10800\":127,\"10900\":128,\"11000\":129,\"11100\":130,\"11200\":131,\"11300\":132,\"11400\":134,\"11500\":135,\"11600\":136,\"11700\":137,\"11800\":138,\"11900\":139,\"12000\":141,\"12100\":142,\"12200\":143,\"12300\":144,\"12400\":145,\"12500\":147,\"12600\":148,\"12700\":149,\"12800\":150,\"12900\":151,\"13000\":152,\"13100\":154,\"13200\":155,\"13300\":156,\"13400\":157,\"13500\":158,\"13600\":159,\"13700\":161,\"13800\":162,\"13900\":163,\"14000\":164,\"14100\":165,\"14200\":167,\"14300\":168,\"14400\":169,\"14500\":170,\"14600\":171,\"14700\":172,\"14800\":174,\"14900\":175,\"15000\":176,\"15100\":177,\"15200\":178,\"15300\":179,\"15400\":181,\"15500\":182,\"15600\":183,\"15700\":184,\"15800\":185,\"15900\":187,\"16000\":188,\"16100\":189,\"16200\":190,\"16300\":191,\"16400\":192,\"16500\":194,\"16600\":195,\"16700\":196,\"16800\":197,\"16900\":198,\"17000\":199,\"17100\":201,\"17200\":202,\"17300\":203,\"17400\":204,\"17500\":205,\"17600\":207,\"17700\":208,\"17800\":209,\"17900\":210,\"18000\":211,\"18100\":212,\"18200\":214,\"18300\":215,\"18400\":216,\"18500\":217,\"18600\":218,\"18700\":219,\"18800\":221,\"18900\":222,\"19000\":223,\"19100\":224,\"19200\":225,\"19300\":227,\"19400\":228,\"19500\":229,\"19600\":230,\"19700\":231,\"19800\":232,\"19900\":234,\"20000\":235,\"20100\":235,\"20200\":118,\"20300\":118,\"20400\":119,\"20500\":119,\"20600\":121,\"20700\":121,\"20800\":122,\"20900\":122,\"21000\":123,\"21100\":123,\"21200\":124,\"21300\":124,\"21400\":125,\"21500\":125,\"21600\":127,\"21700\":127,\"21800\":128,\"21900\":128,\"22000\":129}")?);
c.define("m_compx_x11_dpi","STEP_ENTRIES",c.method(c.method(c.method(c.global("Object"),S("entries"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STEP_MAP")?])?,S("map"),&[c.func(v_callback_55,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_52,false,Some(this),&[])])?);
c.define("m_compx_x11_dpi","X11_DPI_VALUES",c.method(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"STEP_ENTRIES")?,S("map"),&[c.func(v_callback_59,false,Some(this),&[])])?);
c.define("m_compx_x11_dpi","LOW_REVERSE",c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"reverseRange")?,U,&[D(50.0),D(10000.0)])?);
c.define("m_compx_x11_dpi","MID_REVERSE",c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"reverseRange")?,U,&[D(10100.0),D(12000.0)])?);
c.define("m_compx_x11_dpi","HIGH_REVERSE",c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"reverseRange")?,U,&[D(12100.0),D(20000.0)])?);
c.define("m_compx_x11_dpi","BOTH_REVERSE",c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"reverseRange")?,U,&[D(20100.0),D(22000.0)])?);
Ok(U)
}
// callback @ 93
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_target_3=caps[0];
let v_value_6=Cell::new(U);
let v_v_7=arg(args,0);store(&v_value_6,c.get(v_v_7,D(0.0))?);
Ok(B(c.cmp(v_value_6.get(),c.val(v_target_3))>=0.0))
}
// nearestX11Dpi @ 91
fn v_nearestX11Dpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{
let v_target_3=c.slot(U);
let v_match_4=Cell::new(U);
c.assign(v_target_3,c.method(c.global("Math"),S("min"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MAX")?,c.method(c.global("Math"),S("max"),&[c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MIN")?,c.method(c.global("Math"),S("round"),&[v_dpi_2.get()])?])?])?);
store(&v_match_4,c.method(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"STEP_ENTRIES")?,S("find"),&[c.func(v_callback_5,false,Some(this),&[v_target_3])])?);
return Ok({if c.truth(v_match_4.get()){c.get(v_match_4.get(),D(0.0))?}else{c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_MAX")?}});
}
Ok(U)
}
// encodeX11DpiByte @ 97
fn v_encodeX11DpiByte_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_9=Cell::new(U);
store(&v_dpi_9,arg(args,0));
{
let v_value_10=Cell::new(U);
let v_byte_11=Cell::new(U);
store(&v_value_10,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"nearestX11Dpi")?,U,&[v_dpi_9.get()])?);
store(&v_byte_11,c.get(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STEP_MAP")?,v_value_10.get())?);
if c.truth(B(c.eq(v_byte_11.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported DPI: "),v_dpi_9.get(),S("")])])?);}
return Ok(v_byte_11.get());
}
Ok(U)
}
// reverseRange @ 104
fn v_reverseRange_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_min_13=Cell::new(U);
let v_max_14=Cell::new(U);
store(&v_min_13,arg(args,0));
store(&v_max_14,arg(args,1));
{
let v_table_15=Cell::new(U);
store(&v_table_15,c.new_(c.global("Map"),&[])?);
{'v_loop_16: for elem in c.items(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"STEP_ENTRIES")?)?{c.step()?;let v_dpi_17=Cell::new(U);
let v_byte_18=Cell::new(U);let v_v_19=elem;store(&v_dpi_17,c.get(v_v_19,D(0.0))?);store(&v_byte_18,c.get(v_v_19,D(1.0))?);'v_loop_16_next: {{

if c.truth({let left=B(c.cmp(v_dpi_17.get(),v_min_13.get())<0.0);if !c.truth(left){B(c.cmp(v_dpi_17.get(),v_max_14.get())>0.0)}else{left}}){break 'v_loop_16_next;}
if c.truth(B(!c.truth(c.method(v_table_15.get(),S("has"),&[v_byte_18.get()])?))){let _=c.method(v_table_15.get(),S("set"),&[v_byte_18.get(),v_dpi_17.get()])?;}
}}}}
return Ok(v_table_15.get());
}
Ok(U)
}
// checksum @ 120
fn v_checksum_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buffer_21=Cell::new(U);
store(&v_buffer_21,arg(args,0));
{
let v_sum_22=Cell::new(U);
store(&v_sum_22,D(0.0));
{let v_i_24=Cell::new(U);store(&v_i_24,D(3.0));'v_loop_23: while c.truth(B(c.cmp(v_i_24.get(),D(49.0))<=0.0)){c.step()?;'v_loop_23_next: {let _={store(&v_sum_22,D((c.int(c.add(v_sum_22.get(),c.get(v_buffer_21.get(),v_i_24.get())?))&c.int(D(65535.0)))as f64))};}let _={let old=v_i_24.get();let new=c.add(old,D(1.0));store(&v_i_24,new);old};}}
return Ok(v_sum_22.get());
}
Ok(U)
}
// buildX11DpiReport @ 130
fn v_buildX11DpiReport_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_26=Cell::new(U);
store(&v_config_26,arg(args,0));
{
let v_buffer_27=Cell::new(U);
let v_base_28=Cell::new(U);
let v_mask_29=Cell::new(U);
let v_mirroredMask_30=Cell::new(U);
let v_sum_31=Cell::new(U);
store(&v_buffer_27,c.new_(c.global("Uint8Array"),&[D(56.0)])?);
store(&v_base_28,{if c.truth({let left={let left={let left=c.get(v_config_26.get(),S("base"))?;if c.truth(left){B(c.cmp(c.get(c.get(v_config_26.get(),S("base"))?,S("length"))?,D(52.0))>=0.0)}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_config_26.get(),S("base"))?,D(0.0))?,c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_config_26.get(),S("base"))?,D(1.0))?,D(56.0)))}else{left}}){c.get(v_config_26.get(),S("base"))?}else{Null}});
if c.truth(v_base_28.get()){{

let _=c.method(v_buffer_27.get(),S("set"),&[c.method(v_base_28.get(),S("subarray"),&[D(0.0),D(56.0)])?])?;
}}else{{

let _={let obj=v_buffer_27.get();let key=D(25.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(29.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(33.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(34.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(35.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(38.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(39.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(40.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(42.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(43.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(44.0);c.set(obj,key,D(64.0))?};
let _={let obj=v_buffer_27.get();let key=D(46.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(47.0);c.set(obj,key,D(255.0))?};
let _={let obj=v_buffer_27.get();let key=D(48.0);c.set(obj,key,D(255.0))?};
}}
let _={let obj=v_buffer_27.get();let key=D(0.0);c.set(obj,key,c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?)?};
let _={let obj=v_buffer_27.get();let key=D(1.0);c.set(obj,key,D(56.0))?};
let _={let obj=v_buffer_27.get();let key=D(2.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_buffer_27.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_buffer_27.get(),D(3.0))?)&c.int(D(240.0)))as f64))|c.int({if c.truth(c.get(v_config_26.get(),S("angleSnap"))?){D(1.0)}else{D(0.0)}}))as f64))?};
let _={let obj=v_buffer_27.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_buffer_27.get(),D(4.0))?)&c.int(D(240.0)))as f64))|c.int({if c.truth(c.get(v_config_26.get(),S("rippleControl"))?){D(1.0)}else{D(0.0)}}))as f64))?};
if c.truth(B(!c.eq(c.get(v_config_26.get(),S("motionSync"))?,U))){let _={let obj=v_buffer_27.get();let key=D(4.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_buffer_27.get(),D(4.0))?)&c.int(D((!c.int(D(16.0)))as f64)))as f64))|c.int({if c.truth(c.get(v_config_26.get(),S("motionSync"))?){D(16.0)}else{D(0.0)}}))as f64))?};}
let _={let obj=v_buffer_27.get();let key=D(5.0);c.set(obj,key,{let left=c.get(v_config_26.get(),S("enabledMask"))?;if left.nil(){{if c.truth(v_base_28.get()){c.get(v_base_28.get(),D(5.0))?}else{D(63.0)}}}else{left}})?};
store(&v_mask_29,c.get(v_buffer_27.get(),D(6.0))?);
store(&v_mirroredMask_30,c.get(v_buffer_27.get(),D(7.0))?);
{let v_i_33=Cell::new(U);store(&v_i_33,D(0.0));'v_loop_32: while c.truth(B(c.cmp(v_i_33.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_32_next: {{
let v_dpi_34=Cell::new(U);
let v_bit_35=Cell::new(U);
let v_encoded_36=Cell::new(U);
let v_high_37=Cell::new(U);
store(&v_dpi_34,{let left={let left=c.get(c.get(v_config_26.get(),S("stages"))?,v_i_33.get())?;if left.nil(){c.get(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_DEFAULT_STAGES")?,v_i_33.get())?}else{left}};if left.nil(){D(800.0)}else{left}});
if c.truth({let left=v_base_28.get();if c.truth(left){B(c.eq(v_dpi_34.get(),D(0.0)))}else{left}}){break 'v_loop_32_next;}
store(&v_bit_35,D((c.int(D(1.0))<<(c.int(v_i_33.get())&31))as f64));
store(&v_encoded_36,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"encodeX11DpiByte")?,U,&[v_dpi_34.get()])?);
store(&v_high_37,{let left={let left=B(c.cmp(v_dpi_34.get(),D(10100.0))>=0.0);if c.truth(left){B(c.cmp(v_dpi_34.get(),D(12000.0))<=0.0)}else{left}};if !c.truth(left){{let left=B(c.cmp(v_dpi_34.get(),D(20100.0))>=0.0);if c.truth(left){B(c.cmp(v_dpi_34.get(),D(22000.0))<=0.0)}else{left}}}else{left}});
if c.truth({let left={let left={let left=v_base_28.get();if c.truth(left){B(c.eq(c.get(v_buffer_27.get(),c.add(D(8.0),v_i_33.get()))?,v_encoded_36.get()))}else{left}};if c.truth(left){B(c.eq(c.call(c.global("Boolean"),U,&[D((c.int(v_mask_29.get())&c.int(v_bit_35.get()))as f64)])?,B(c.cmp(v_dpi_34.get(),D(12000.0))>0.0)))}else{left}};if c.truth(left){B(c.eq(B(c.eq(c.get(v_buffer_27.get(),c.add(D(16.0),v_i_33.get()))?,D(1.0))),v_high_37.get()))}else{left}}){break 'v_loop_32_next;}
let _={store(&v_mask_29,D((c.int(D((c.int(v_mask_29.get())&c.int(D((!c.int(v_bit_35.get()))as f64)))as f64))|c.int({if c.truth(B(c.cmp(v_dpi_34.get(),D(12000.0))>0.0)){v_bit_35.get()}else{D(0.0)}}))as f64))};
let _={store(&v_mirroredMask_30,D((c.int(D((c.int(v_mirroredMask_30.get())&c.int(D((!c.int(v_bit_35.get()))as f64)))as f64))|c.int({if c.truth(B(c.cmp(v_dpi_34.get(),D(12000.0))>0.0)){v_bit_35.get()}else{D(0.0)}}))as f64))};
let _={let obj=v_buffer_27.get();let key=c.add(D(8.0),v_i_33.get());c.set(obj,key,v_encoded_36.get())?};
let _={let obj=v_buffer_27.get();let key=c.add(D(16.0),v_i_33.get());c.set(obj,key,{if c.truth(v_high_37.get()){D(1.0)}else{D(0.0)}})?};
}}let _={let old=v_i_33.get();let new=c.add(old,D(1.0));store(&v_i_33,new);old};}}
let _={let obj=v_buffer_27.get();let key=D(6.0);c.set(obj,key,v_mask_29.get())?};
let _={let obj=v_buffer_27.get();let key=D(7.0);c.set(obj,key,v_mirroredMask_30.get())?};
let _={let obj=v_buffer_27.get();let key=D(24.0);c.set(obj,key,c.get(v_config_26.get(),S("activeStage"))?)?};
if c.truth(B(!c.truth(v_base_28.get()))){let _={let obj=v_buffer_27.get();let key=D(49.0);c.set(obj,key,D(2.0))?};}
store(&v_sum_31,c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"checksum")?,U,&[v_buffer_27.get()])?);
let _={let obj=v_buffer_27.get();let key=D(50.0);c.set(obj,key,D((c.int(D((c.int(v_sum_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_buffer_27.get();let key=D(51.0);c.set(obj,key,D((c.int(v_sum_31.get())&c.int(D(255.0)))as f64))?};
return Ok({if c.truth(c.get(v_config_26.get(),S("wired"))?){c.method(v_buffer_27.get(),S("subarray"),&[D(0.0),D(52.0)])?}else{v_buffer_27.get()}});
}
Ok(U)
}
// decodeX11DpiReport @ 198
fn v_decodeX11DpiReport_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_39=Cell::new(U);
store(&v_data_39,arg(args,0));
{
let v_buffer_40=Cell::new(U);
let v_expected_41=Cell::new(U);
let v_stages_42=Cell::new(U);
let v_activeStage_43=Cell::new(U);
store(&v_buffer_40,v_data_39.get());
if c.truth({let left={let left=B(c.cmp(c.get(v_buffer_40.get(),S("length"))?,D(2.0))>=0.0);if c.truth(left){B(c.eq(c.get(v_buffer_40.get(),D(0.0))?,D(56.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_buffer_40.get(),D(1.0))?,D(1.0)))}else{left}}){{
let v_full_44=Cell::new(U);
store(&v_full_44,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_buffer_40.get(),S("length"))?,D(1.0))])?);
let _=c.method(v_full_44.get(),S("set"),&[v_buffer_40.get(),D(1.0)])?;
let _={let obj=v_full_44.get();let key=D(0.0);c.set(obj,key,c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?)?};
let _={store(&v_buffer_40,v_full_44.get())};
}}
if c.truth(B(c.cmp(c.get(v_buffer_40.get(),S("length"))?,D(52.0))<0.0)){return Ok(Null);}
if c.truth({let left={let left=B(!c.eq(c.get(v_buffer_40.get(),D(0.0))?,c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_REPORT_ID")?));if !c.truth(left){B(!c.eq(c.get(v_buffer_40.get(),D(1.0))?,D(56.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_buffer_40.get(),D(2.0))?,D(1.0)))}else{left}}){return Ok(Null);}
store(&v_expected_41,D((c.int(D((c.int(D((c.int(c.get(v_buffer_40.get(),D(50.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_buffer_40.get(),D(51.0))?))as f64))&c.int(D(65535.0)))as f64));
if c.truth(B(!c.eq(c.call(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"checksum")?,U,&[v_buffer_40.get()])?,v_expected_41.get()))){return Ok(Null);}
store(&v_stages_42,c.list(&[]));
{let v_i_46=Cell::new(U);store(&v_i_46,D(0.0));'v_loop_45: while c.truth(B(c.cmp(v_i_46.get(),c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"X11_DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_45_next: {{
let v_byte_47=Cell::new(U);
let v_maskSet_48=Cell::new(U);
let v_highSet_49=Cell::new(U);
let v_table_50=Cell::new(U);
let v_dpi_51=Cell::new(U);
store(&v_byte_47,c.get(v_buffer_40.get(),c.add(D(8.0),v_i_46.get()))?);
store(&v_maskSet_48,B(c.eq(D((c.int(D((c.int(c.get(v_buffer_40.get(),D(6.0))?)>>(c.int(v_i_46.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0))));
store(&v_highSet_49,B(c.eq(c.get(v_buffer_40.get(),c.add(D(16.0),v_i_46.get()))?,D(1.0))));
store(&v_table_50,{if c.truth({let left=v_maskSet_48.get();if c.truth(left){v_highSet_49.get()}else{left}}){c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"BOTH_REVERSE")?}else{{if c.truth(v_maskSet_48.get()){c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"HIGH_REVERSE")?}else{{if c.truth(v_highSet_49.get()){c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"MID_REVERSE")?}else{c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"LOW_REVERSE")?}}}}}});
store(&v_dpi_51,{let left=c.method(v_table_50.get(),S("get"),&[v_byte_47.get()])?;if left.nil(){c.method(c.load("m_compx_x11_dpi",super::m_compx_x11_dpi::init,"LOW_REVERSE")?,S("get"),&[v_byte_47.get()])?}else{left}});
if c.truth(B(c.eq(v_dpi_51.get(),U))){{

if c.truth(B(c.eq(D((c.int(D((c.int(c.get(v_buffer_40.get(),D(5.0))?)>>(c.int(v_i_46.get())&31))as f64))&c.int(D(1.0)))as f64),D(1.0)))){return Ok(Null);}
let _=c.method(v_stages_42.get(),S("push"),&[D(0.0)])?;
break 'v_loop_45_next;
}}
let _=c.method(v_stages_42.get(),S("push"),&[v_dpi_51.get()])?;
}}let _={let old=v_i_46.get();let new=c.add(old,D(1.0));store(&v_i_46,new);old};}}
store(&v_activeStage_43,c.method(c.global("Math"),S("min"),&[D(6.0),c.method(c.global("Math"),S("max"),&[D(1.0),c.get(v_buffer_40.get(),D(24.0))?])?])?);
return Ok(c.obj(&[(S("stages"),v_stages_42.get()),
(S("activeStage"),v_activeStage_43.get()),
(S("angleSnap"),B(c.eq(D((c.int(c.get(v_buffer_40.get(),D(3.0))?)&c.int(D(15.0)))as f64),D(1.0)))),
(S("rippleControl"),B(c.eq(D((c.int(c.get(v_buffer_40.get(),D(4.0))?)&c.int(D(15.0)))as f64),D(1.0)))),
(S("motionSync"),B(!c.eq(D((c.int(c.get(v_buffer_40.get(),D(4.0))?)&c.int(D(16.0)))as f64),D(0.0)))),
(S("enabledMask"),c.get(v_buffer_40.get(),D(5.0))?),
(S("base"),c.method(v_buffer_40.get(),S("slice"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_buffer_40.get(),S("length"))?,D(56.0)])?])?)]));
}
Ok(U)
}
// callback @ 87
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_53=Cell::new(U);
let v_b_54=Cell::new(U);
store(&v_a_53,arg(args,0));
store(&v_b_54,arg(args,1));
Ok(D(c.num(c.get(v_a_53.get(),D(0.0))?)-c.num(c.get(v_b_54.get(),D(0.0))?)))
}
// callback @ 86
fn v_callback_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_56=Cell::new(U);
let v_byte_57=Cell::new(U);
let v_v_58=arg(args,0);store(&v_dpi_56,c.get(v_v_58,D(0.0))?);store(&v_byte_57,c.get(v_v_58,D(1.0))?);
Ok(c.list(&[c.call(c.global("Number"),U,&[v_dpi_56.get()])?,v_byte_57.get()]))
}
// callback @ 89
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_60=Cell::new(U);
let v_v_61=arg(args,0);store(&v_dpi_60,c.get(v_v_61,D(0.0))?);
Ok(v_dpi_60.get())
}
