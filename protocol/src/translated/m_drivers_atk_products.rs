// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/atk/products.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_atk_products","atkCatalogSensorToSensor",c.func(v_atkCatalogSensorToSensor_1,false,None,&[]));
c.define("m_drivers_atk_products","atkCatalogDevice",c.func(v_atkCatalogDevice_4,false,None,&[]));
c.define("m_drivers_atk_products","atkCatalogSensorForCidMid",c.func(v_atkCatalogSensorForCidMid_16,false,None,&[]));
c.define("m_drivers_atk_products","atkProductFor",c.func(v_atkProductFor_27,false,None,&[]));
c.define("m_drivers_atk_products","ATK_PRODUCTS",c.literal("{\"1,3\":{\"brand\":\"ATK\",\"model\":\"A9 Ultimate\",\"sensor\":\"PAW3950Ultra\",\"verified\":true},\"1,8\":{\"brand\":\"ATK\",\"model\":\"F1 Ultimate 2.0\",\"sensor\":\"PAW3950Ultra\",\"verified\":true},\"1,31\":{\"brand\":\"ATK\",\"model\":\"A9 Mini +\",\"sensor\":\"PAW3955Master\",\"verified\":false},\"1,52\":{\"brand\":\"ATK\",\"model\":\"A9 Mini +\",\"sensor\":\"PAW3955Master\",\"verified\":true},\"2,11\":{\"brand\":\"VXE\",\"model\":\"R1\",\"sensor\":\"PAW3395\",\"family\":\"r1\",\"verified\":false},\"2,12\":{\"brand\":\"VXE\",\"model\":\"R1\",\"sensor\":\"PAW3395\",\"family\":\"r1\",\"verified\":true},\"2,27\":{\"brand\":\"VXE\",\"model\":\"R1 Pro Max\",\"sensor\":\"PAW3395\",\"family\":\"r1\",\"verified\":true},\"2,29\":{\"brand\":\"VXE\",\"model\":\"R1 SE\",\"sensor\":\"PAW3395SE\",\"family\":\"r1\",\"verified\":true},\"2,32\":{\"brand\":\"VXE\",\"model\":\"R1 SE+\",\"sensor\":\"PAW3395SE\",\"family\":\"r1\",\"verified\":true},\"2,39\":{\"brand\":\"ATK\",\"model\":\"X1 Pro Max\",\"sensor\":\"PAW3950\",\"verified\":true},\"2,83\":{\"brand\":\"ATK\",\"model\":\"A9 Plus Nearlink\",\"sensor\":\"PAW3395\",\"maxPollingHz\":1000,\"verified\":true}}")?);
c.define("m_drivers_atk_products","ATK_COMPX_PRODUCTS",c.obj(&[(S("2,8"),c.obj(&[(S("brand"),S("VXE")),
(S("model"),S("R1 Pro")),
(S("sensor"),S("PAW3395")),
(S("family"),S("r1")),
(S("verified"),B(true))])),
(S("2,28"),c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,S("2,27"))?)]));
c.define("m_drivers_atk_products","COMPX_VENDOR_ID",D(13652.0));
c.define("m_drivers_atk_products","ATK_COMPX_PRODUCT_IDS",c.list(&[D(62858.0),D(62860.0),D(62862.0),D(62863.0)]));
c.define("m_drivers_atk_products","ATK_VENDOR_PAGE_PRODUCT_IDS",c.list(&[D(4853.0)]));
Ok(U)
}
// atkCatalogSensorToSensor @ 7
fn v_atkCatalogSensorToSensor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_2=Cell::new(U);
store(&v_sensor_2,arg(args,0));
{

'v_switch_3:{let disc=v_sensor_2.get();let start=if c.eq(disc,S("PAW3950Ultra")){0}else if c.eq(disc,S("PAW3950")){1}else if c.eq(disc,S("PAW3950DM")){2}else if c.eq(disc,S("PAW3395Ultra")){3}else if c.eq(disc,S("PAW3395")){4}else if c.eq(disc,S("PAW3395SE")){5}else if c.eq(disc,S("PAW3315")){6}else if c.eq(disc,S("PAW3311")){7}else if c.eq(disc,S("PAW3320")){8}else if c.eq(disc,S("CORE26K")){9}else if c.eq(disc,S("PAW3955Master")){10}else {11};if start<=0 {}
if start<=1 {}
if start<=2 {}
if start<=3 {}
if start<=4 {}
if start<=5 {}
if start<=6 {}
if start<=7 {}
if start<=8 {}
if start<=9 {}
if start<=10 {return Ok(v_sensor_2.get());}
if start<=11 {return Ok(Null);}}
}
Ok(U)
}
// callback @ 37
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_vendorId_5=caps[0];
let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
Ok(B(c.eq(c.get(v_device_12.get(),S("vendorId"))?,c.val(v_vendorId_5))))
}
// callback @ 41
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_first_10=caps[0];
let v_entry_15=Cell::new(U);
store(&v_entry_15,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_entry_15.get(),S("brand"))?,c.get(c.val(v_first_10),S("brand"))?));if c.truth(left){B(c.eq(c.get(v_entry_15.get(),S("model"))?,c.get(c.val(v_first_10),S("model"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_entry_15.get(),S("sensor"))?,c.get(c.val(v_first_10),S("sensor"))?))}else{left}})
}
// atkCatalogDevice @ 30
fn v_atkCatalogDevice_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_5=c.slot(U);
let v_productId_6=Cell::new(U);
let v_cidMid_7=Cell::new(U);
c.assign(v_vendorId_5,arg(args,0));
store(&v_productId_6,arg(args,1));
store(&v_cidMid_7,arg(args,2));
{
let v_byUsbId_8=Cell::new(U);
let v_byCidMid_9=Cell::new(U);
let v_first_10=c.slot(U);
store(&v_byUsbId_8,c.call(c.load("m_drivers_atk_device_catalog_generated",super::m_drivers_atk_device_catalog_generated::init,"atkDeviceForHid")?,U,&[c.val(v_vendorId_5),v_productId_6.get(),v_cidMid_7.get()])?);
if c.truth({let left={let left=v_byUsbId_8.get();if !c.truth(left){B(!c.truth(v_cidMid_7.get()))}else{left}};if !c.truth(left){B(c.cmp(c.get(c.call(c.load("m_drivers_atk_device_catalog_generated",super::m_drivers_atk_device_catalog_generated::init,"atkDevicesForHid")?,U,&[c.val(v_vendorId_5),v_productId_6.get()])?,S("length"))?,D(0.0))>0.0)}else{left}}){return Ok(v_byUsbId_8.get());}
store(&v_byCidMid_9,c.method(c.call(c.load("m_drivers_atk_device_catalog_generated",super::m_drivers_atk_device_catalog_generated::init,"atkDevicesForCidMid")?,U,&[v_cidMid_7.get()])?,S("filter"),&[c.func(v_callback_11,false,Some(this),&[v_vendorId_5])])?);
if c.truth(B(c.eq(c.get(v_byCidMid_9.get(),S("length"))?,D(0.0)))){return Ok(U);}
let v_v_13=v_byCidMid_9.get();c.assign(v_first_10,c.get(v_v_13,D(0.0))?);
return Ok({if c.truth(c.method(v_byCidMid_9.get(),S("every"),&[c.func(v_callback_14,false,Some(this),&[v_first_10])])?){c.val(v_first_10)}else{U}});
}
Ok(U)
}
// callback @ 53
fn v_callback_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_vendorId_18=caps[0];
let v_device_23=Cell::new(U);
store(&v_device_23,arg(args,0));
Ok(B(c.eq(c.get(v_device_23.get(),S("vendorId"))?,c.val(v_vendorId_18))))
}
// callback @ 56
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_25=Cell::new(U);
store(&v_device_25,arg(args,0));
Ok(c.call(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"atkCatalogSensorToSensor")?,U,&[c.get(v_device_25.get(),S("sensor"))?])?)
}
// atkCatalogSensorForCidMid @ 50
fn v_atkCatalogSensorForCidMid_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_cidMid_17=Cell::new(U);
let v_vendorId_18=c.slot(U);
store(&v_cidMid_17,arg(args,0));
c.assign(v_vendorId_18,arg(args,1));
{
let v_devices_19=Cell::new(U);
let v_sensors_20=Cell::new(U);
let v_only_21=Cell::new(U);
if c.truth(B(!c.truth(v_cidMid_17.get()))){return Ok(Null);}
store(&v_devices_19,c.method(c.call(c.load("m_drivers_atk_device_catalog_generated",super::m_drivers_atk_device_catalog_generated::init,"atkDevicesForCidMid")?,U,&[v_cidMid_17.get()])?,S("filter"),&[c.func(v_callback_22,false,Some(this),&[v_vendorId_18])])?);
if c.truth(B(c.eq(c.get(v_devices_19.get(),S("length"))?,D(0.0)))){return Ok(Null);}
store(&v_sensors_20,c.new_(c.global("Set"),&[c.method(v_devices_19.get(),S("map"),&[c.func(v_callback_24,false,Some(this),&[])])?])?);
let v_v_26=v_sensors_20.get();store(&v_only_21,c.get(v_v_26,D(0.0))?);
return Ok({if c.truth({let left=B(c.eq(c.get(v_sensors_20.get(),S("size"))?,D(1.0)));if c.truth(left){v_only_21.get()}else{left}}){v_only_21.get()}else{Null}});
}
Ok(U)
}
// atkProductFor @ 97
fn v_atkProductFor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_vendorId_28=Cell::new(U);
let v_cidMid_29=Cell::new(U);
store(&v_vendorId_28,arg(args,0));
store(&v_cidMid_29,arg(args,1));
{

return Ok({let left={let left={if c.truth(B(c.eq(v_vendorId_28.get(),c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"COMPX_VENDOR_ID")?))){c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_COMPX_PRODUCTS")?,v_cidMid_29.get())?}else{U}};if left.nil(){c.get(c.load("m_drivers_atk_products",super::m_drivers_atk_products::init,"ATK_PRODUCTS")?,v_cidMid_29.get())?}else{left}};if left.nil(){Null}else{left}});
}
Ok(U)
}
