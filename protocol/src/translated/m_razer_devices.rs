// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// razer/devices.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_razer_devices","transactionIdFor",c.func(v_transactionIdFor_1,false,None,&[]));
c.define("m_razer_devices","RATES_1K",c.list(&[D(125.0),D(500.0),D(1000.0)]));
c.define("m_razer_devices","RATES_8K",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_razer_devices","TRANSACTION_3F",c.literal("[80,89,90,92,96,100,101,111,112,114,115,124,125,132,140,122,123,110,113,152]")?);
c.define("m_razer_devices","TRANSACTION_1F",c.literal("[98,108,119,128,133,134,136,141,143,144,148,150,153,154,156,158,159,161,164,165,166,167,168,170,171,175,176,178,179,180,182,183,184,185,190,191,192,193,194,195,196,197,199,200,203,204,205,208,209,211,212,214,215,222,223,218,219,224,239,240,226,227,231,232]")?);
c.define("m_razer_devices","DPI_PRE_CHROMA",D(8200.0));
c.define("m_razer_devices","DPI_CHROMA",D(16000.0));
c.define("m_razer_devices","DPI_FOCUS",D(20000.0));
c.define("m_razer_devices","DPI_FOCUS_PRO",D(30000.0));
c.define("m_razer_devices","DPI_FOCUS_PRO_35K",D(35000.0));
c.define("m_razer_devices","DPI_DEATHADDER_V4_PRO",D(45000.0));
c.define("m_razer_devices","DPI_FOCUS_PRO_50K",D(50000.0));
c.define("m_razer_devices","STANDARD",c.obj(&[(S("transport"),S("standard")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?),
(S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?),
(S("hasBattery"),B(false)),
(S("vendorControlInterface"),B(true)),
(S("highRatePolling"),B(false)),
(S("liftOff"),B(false)),
(S("asymmetricLiftOff"),B(false)),
(S("verified"),B(false))]));
c.define("m_razer_devices","STANDARD_WIRELESS",{let v_obj_3=c.obj(&[]);c.copy(v_obj_3,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_3,S("wireless"),B(true))?;
c.set(v_obj_3,S("hasBattery"),B(true))?;v_obj_3});
c.define("m_razer_devices","INDEX3",{let v_obj_4=c.obj(&[]);c.copy(v_obj_4,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_4,S("transport"),S("index3"))?;
c.set(v_obj_4,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;v_obj_4});
c.define("m_razer_devices","ATHERIS_RECEIVER",{let v_obj_5=c.obj(&[]);c.copy(v_obj_5,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_5,S("transport"),S("atheris-receiver"))?;
c.set(v_obj_5,S("wireless"),B(true))?;
c.set(v_obj_5,S("hasBattery"),B(true))?;
c.set(v_obj_5,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?)?;v_obj_5});
c.define("m_razer_devices","MODERN_WIRED",c.obj(&[(S("transport"),S("new-receiver")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?),
(S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?),
(S("hasBattery"),B(true)),
(S("highRatePolling"),B(false)),
(S("liftOff"),B(false)),
(S("asymmetricLiftOff"),B(false)),
(S("verified"),B(false))]));
c.define("m_razer_devices","MODERN_RECEIVER",{let v_obj_6=c.obj(&[]);c.copy(v_obj_6,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_6,S("wireless"),B(true))?;
c.set(v_obj_6,S("highRatePolling"),B(true))?;v_obj_6});
c.define("m_razer_devices","LEGACY_RECEIVER",{let v_obj_7=c.obj(&[]);c.copy(v_obj_7,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_7,S("highRatePolling"),B(false))?;v_obj_7});
c.define("m_razer_devices","HYPERPOLLING_RECEIVER",{let v_obj_8=c.obj(&[]);c.copy(v_obj_8,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_8,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_8,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;v_obj_8});
c.define("m_razer_devices","VIPER_RECEIVER_WIRED",{let v_obj_9=c.obj(&[]);c.copy(v_obj_9,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_9,S("transport"),S("viper-receiver"))?;v_obj_9});
c.define("m_razer_devices","VIPER_RECEIVER_WIRELESS",{let v_obj_10=c.obj(&[]);c.copy(v_obj_10,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_10,S("transport"),S("viper-receiver"))?;v_obj_10});
c.define("m_razer_devices","DEATHADDER_ESSENTIAL",c.obj(&[(S("transport"),S("standard")),
(S("wireless"),B(false)),
(S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?),
(S("maxDpi"),D(6400.0)),
(S("hasBattery"),B(false)),
(S("vendorControlInterface"),B(true)),
(S("highRatePolling"),B(false)),
(S("liftOff"),B(false)),
(S("asymmetricLiftOff"),B(false)),
(S("verified"),B(false))]));
c.define("m_razer_devices","VIPER_V2_PRO",c.obj(&[(S("transport"),S("new-receiver")),
(S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?),
(S("hasBattery"),B(true)),
(S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?),
(S("liftOff"),B(true)),
(S("asymmetricLiftOff"),B(true)),
(S("buttonLayout"),S("standard5")),
(S("verified"),B(true))]));
c.define("m_razer_devices","VIPER_V3_PRO",c.obj(&[(S("transport"),S("viper-receiver")),
(S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?),
(S("hasBattery"),B(true)),
(S("liftOff"),B(true)),
(S("asymmetricLiftOff"),B(true)),
(S("buttonMapping"),B(true)),
(S("buttonLayout"),S("standard5")),
(S("verified"),B(true))]));
c.define("m_razer_devices","PRODUCT_DEFINITIONS",c.list(&[c.list(&[D(165.0),{let v_obj_11=c.obj(&[]);c.set(v_obj_11,S("model"),S("Viper V2 Pro"))?;
c.set(v_obj_11,S("wireless"),B(false))?;
c.set(v_obj_11,S("highRatePolling"),B(false))?;
c.copy(v_obj_11,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_V2_PRO")?)?;v_obj_11}]),c.list(&[D(166.0),{let v_obj_12=c.obj(&[]);c.set(v_obj_12,S("model"),S("Viper V2 Pro"))?;
c.set(v_obj_12,S("wireless"),B(true))?;
c.set(v_obj_12,S("highRatePolling"),B(true))?;
c.copy(v_obj_12,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_V2_PRO")?)?;v_obj_12}]),c.list(&[D(192.0),{let v_obj_13=c.obj(&[]);c.set(v_obj_13,S("model"),S("Viper V3 Pro"))?;
c.set(v_obj_13,S("wireless"),B(false))?;
c.set(v_obj_13,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?)?;
c.set(v_obj_13,S("highRatePolling"),B(false))?;
c.copy(v_obj_13,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_V3_PRO")?)?;v_obj_13}]),c.list(&[D(193.0),{let v_obj_14=c.obj(&[]);c.set(v_obj_14,S("model"),S("Viper V3 Pro"))?;
c.set(v_obj_14,S("wireless"),B(true))?;
c.set(v_obj_14,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_14,S("highRatePolling"),B(true))?;
c.copy(v_obj_14,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_V3_PRO")?)?;
c.set(v_obj_14,S("extendedPollingCommitTransactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?)?;v_obj_14}]),c.list(&[D(110.0),{let v_obj_15=c.obj(&[]);c.set(v_obj_15,S("model"),S("DeathAdder Essential"))?;
c.copy(v_obj_15,c.load("m_razer_devices",super::m_razer_devices::init,"DEATHADDER_ESSENTIAL")?)?;v_obj_15}]),c.list(&[D(113.0),{let v_obj_16=c.obj(&[]);c.set(v_obj_16,S("model"),S("DeathAdder Essential White Edition"))?;
c.copy(v_obj_16,c.load("m_razer_devices",super::m_razer_devices::init,"DEATHADDER_ESSENTIAL")?)?;v_obj_16}]),c.list(&[D(152.0),{let v_obj_17=c.obj(&[]);c.set(v_obj_17,S("model"),S("DeathAdder Essential (2021)"))?;
c.copy(v_obj_17,c.load("m_razer_devices",super::m_razer_devices::init,"DEATHADDER_ESSENTIAL")?)?;v_obj_17}]),c.list(&[D(21.0),{let v_obj_18=c.obj(&[]);c.set(v_obj_18,S("model"),S("Naga"))?;
c.copy(v_obj_18,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_18,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_18}]),c.list(&[D(31.0),{let v_obj_19=c.obj(&[]);c.set(v_obj_19,S("model"),S("Naga Epic"))?;
c.copy(v_obj_19,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_19,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_19}]),c.list(&[D(32.0),{let v_obj_20=c.obj(&[]);c.set(v_obj_20,S("model"),S("Abyssus 1800"))?;
c.copy(v_obj_20,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_20,S("maxDpi"),D(1800.0))?;v_obj_20}]),c.list(&[D(36.0),{let v_obj_21=c.obj(&[]);c.set(v_obj_21,S("model"),S("Mamba 2012 (Wired)"))?;
c.copy(v_obj_21,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_21,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_21}]),c.list(&[D(37.0),{let v_obj_22=c.obj(&[]);c.set(v_obj_22,S("model"),S("Mamba 2012"))?;
c.copy(v_obj_22,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD_WIRELESS")?)?;
c.set(v_obj_22,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_22}]),c.list(&[D(46.0),{let v_obj_23=c.obj(&[]);c.set(v_obj_23,S("model"),S("Naga 2012"))?;
c.copy(v_obj_23,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_23,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_23}]),c.list(&[D(47.0),{let v_obj_24=c.obj(&[]);c.set(v_obj_24,S("model"),S("Imperator 2012"))?;
c.copy(v_obj_24,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_24,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_24}]),c.list(&[D(50.0),{let v_obj_25=c.obj(&[]);c.set(v_obj_25,S("model"),S("Ouroboros 2012"))?;
c.copy(v_obj_25,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_25,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_25}]),c.list(&[D(52.0),{let v_obj_26=c.obj(&[]);c.set(v_obj_26,S("model"),S("Taipan"))?;
c.copy(v_obj_26,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_26,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_26}]),c.list(&[D(54.0),{let v_obj_27=c.obj(&[]);c.set(v_obj_27,S("model"),S("Naga Hex (Red)"))?;
c.copy(v_obj_27,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_27,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_27}]),c.list(&[D(55.0),{let v_obj_28=c.obj(&[]);c.set(v_obj_28,S("model"),S("DeathAdder 2013"))?;
c.copy(v_obj_28,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_28,S("maxDpi"),D(6400.0))?;v_obj_28}]),c.list(&[D(56.0),{let v_obj_29=c.obj(&[]);c.set(v_obj_29,S("model"),S("DeathAdder 1800"))?;
c.copy(v_obj_29,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_29,S("maxDpi"),D(1800.0))?;v_obj_29}]),c.list(&[D(57.0),{let v_obj_30=c.obj(&[]);c.set(v_obj_30,S("model"),S("Orochi 2013"))?;
c.copy(v_obj_30,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD_WIRELESS")?)?;
c.set(v_obj_30,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_30}]),c.list(&[D(62.0),{let v_obj_31=c.obj(&[]);c.set(v_obj_31,S("model"),S("Naga Epic Chroma (Wired)"))?;
c.copy(v_obj_31,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_31}]),c.list(&[D(63.0),{let v_obj_32=c.obj(&[]);c.set(v_obj_32,S("model"),S("Naga Epic Chroma"))?;
c.copy(v_obj_32,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD_WIRELESS")?)?;v_obj_32}]),c.list(&[D(64.0),{let v_obj_33=c.obj(&[]);c.set(v_obj_33,S("model"),S("Naga 2014"))?;
c.copy(v_obj_33,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_33,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_33}]),c.list(&[D(65.0),{let v_obj_34=c.obj(&[]);c.set(v_obj_34,S("model"),S("Naga Hex"))?;
c.copy(v_obj_34,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_34}]),c.list(&[D(66.0),{let v_obj_35=c.obj(&[]);c.set(v_obj_35,S("model"),S("Abyssus 2014"))?;
c.copy(v_obj_35,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_35,S("maxDpi"),D(1800.0))?;v_obj_35}]),c.list(&[D(67.0),{let v_obj_36=c.obj(&[]);c.set(v_obj_36,S("model"),S("DeathAdder Chroma"))?;
c.copy(v_obj_36,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_36}]),c.list(&[D(68.0),{let v_obj_37=c.obj(&[]);c.set(v_obj_37,S("model"),S("Mamba (Wired)"))?;
c.copy(v_obj_37,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_37}]),c.list(&[D(69.0),{let v_obj_38=c.obj(&[]);c.set(v_obj_38,S("model"),S("Mamba"))?;
c.copy(v_obj_38,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD_WIRELESS")?)?;v_obj_38}]),c.list(&[D(70.0),{let v_obj_39=c.obj(&[]);c.set(v_obj_39,S("model"),S("Mamba Tournament Edition"))?;
c.copy(v_obj_39,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_39}]),c.list(&[D(72.0),{let v_obj_40=c.obj(&[]);c.set(v_obj_40,S("model"),S("Orochi (Wired)"))?;
c.copy(v_obj_40,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_40,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_PRE_CHROMA")?)?;v_obj_40}]),c.list(&[D(76.0),{let v_obj_41=c.obj(&[]);c.set(v_obj_41,S("model"),S("Diamondback Chroma"))?;
c.copy(v_obj_41,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_41,S("verified"),B(true))?;
c.set(v_obj_41,S("standardMatrixLighting"),B(true))?;
c.set(v_obj_41,S("oneRowCustomFrameLedCount"),D(21.0))?;v_obj_41}]),c.list(&[D(79.0),{let v_obj_42=c.obj(&[]);c.set(v_obj_42,S("model"),S("DeathAdder 2000"))?;
c.copy(v_obj_42,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_42,S("maxDpi"),D(2000.0))?;v_obj_42}]),c.list(&[D(95.0),{let v_obj_43=c.obj(&[]);c.set(v_obj_43,S("model"),S("DeathAdder 2000 (Alt)"))?;
c.copy(v_obj_43,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_43,S("maxDpi"),D(2000.0))?;v_obj_43}]),c.list(&[D(80.0),{let v_obj_44=c.obj(&[]);c.set(v_obj_44,S("model"),S("Naga Hex V2"))?;
c.copy(v_obj_44,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_44}]),c.list(&[D(83.0),{let v_obj_45=c.obj(&[]);c.set(v_obj_45,S("model"),S("Naga Chroma"))?;
c.copy(v_obj_45,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_45}]),c.list(&[D(84.0),{let v_obj_46=c.obj(&[]);c.set(v_obj_46,S("model"),S("DeathAdder 3500"))?;
c.copy(v_obj_46,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_46,S("maxDpi"),D(3500.0))?;v_obj_46}]),c.list(&[D(89.0),{let v_obj_47=c.obj(&[]);c.set(v_obj_47,S("model"),S("Lancehead (Wired)"))?;
c.copy(v_obj_47,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_47}]),c.list(&[D(90.0),{let v_obj_48=c.obj(&[]);c.set(v_obj_48,S("model"),S("Lancehead"))?;
c.copy(v_obj_48,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD_WIRELESS")?)?;v_obj_48}]),c.list(&[D(91.0),{let v_obj_49=c.obj(&[]);c.set(v_obj_49,S("model"),S("Abyssus V2"))?;
c.copy(v_obj_49,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_49,S("maxDpi"),D(5000.0))?;v_obj_49}]),c.list(&[D(92.0),{let v_obj_50=c.obj(&[]);c.set(v_obj_50,S("model"),S("DeathAdder Elite"))?;
c.copy(v_obj_50,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_50}]),c.list(&[D(94.0),{let v_obj_51=c.obj(&[]);c.set(v_obj_51,S("model"),S("Abyssus 2000"))?;
c.copy(v_obj_51,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_51,S("maxDpi"),D(2000.0))?;v_obj_51}]),c.list(&[D(96.0),{let v_obj_52=c.obj(&[]);c.set(v_obj_52,S("model"),S("Lancehead Tournament Edition"))?;
c.copy(v_obj_52,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_52}]),c.list(&[D(100.0),{let v_obj_53=c.obj(&[]);c.set(v_obj_53,S("model"),S("Basilisk"))?;
c.copy(v_obj_53,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_53}]),c.list(&[D(101.0),{let v_obj_54=c.obj(&[]);c.set(v_obj_54,S("model"),S("Basilisk Essential"))?;
c.copy(v_obj_54,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_54,S("maxDpi"),D(6400.0))?;v_obj_54}]),c.list(&[D(103.0),{let v_obj_55=c.obj(&[]);c.set(v_obj_55,S("model"),S("Naga Trinity"))?;
c.copy(v_obj_55,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_55}]),c.list(&[D(106.0),{let v_obj_56=c.obj(&[]);c.set(v_obj_56,S("model"),S("Abyssus Elite (D.Va Edition)"))?;
c.copy(v_obj_56,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_56,S("maxDpi"),D(7200.0))?;v_obj_56}]),c.list(&[D(107.0),{let v_obj_57=c.obj(&[]);c.set(v_obj_57,S("model"),S("Abyssus Essential"))?;
c.copy(v_obj_57,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_57,S("maxDpi"),D(7200.0))?;v_obj_57}]),c.list(&[D(108.0),{let v_obj_58=c.obj(&[]);c.set(v_obj_58,S("model"),S("Mamba Elite"))?;
c.copy(v_obj_58,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;v_obj_58}]),c.list(&[D(132.0),{let v_obj_59=c.obj(&[]);c.set(v_obj_59,S("model"),S("DeathAdder V2"))?;
c.copy(v_obj_59,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_59,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?)?;
c.set(v_obj_59,S("dpiStorageByte"),D(0.0))?;v_obj_59}]),c.list(&[D(133.0),{let v_obj_60=c.obj(&[]);c.set(v_obj_60,S("model"),S("Basilisk V2"))?;
c.copy(v_obj_60,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_60,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?)?;v_obj_60}]),c.list(&[D(140.0),{let v_obj_61=c.obj(&[]);c.set(v_obj_61,S("model"),S("DeathAdder V2 Mini"))?;
c.copy(v_obj_61,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_61,S("maxDpi"),D(8500.0))?;v_obj_61}]),c.list(&[D(141.0),{let v_obj_62=c.obj(&[]);c.set(v_obj_62,S("model"),S("Naga Left-Handed Edition 2020"))?;
c.copy(v_obj_62,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_62,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?)?;v_obj_62}]),c.list(&[D(145.0),{let v_obj_63=c.obj(&[]);c.set(v_obj_63,S("model"),S("Viper 8KHz"))?;
c.copy(v_obj_63,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_63,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS")?)?;
c.set(v_obj_63,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_63,S("highRatePolling"),B(true))?;v_obj_63}]),c.list(&[D(161.0),{let v_obj_64=c.obj(&[]);c.set(v_obj_64,S("model"),S("DeathAdder V2 Lite"))?;
c.copy(v_obj_64,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_64,S("maxDpi"),D(8500.0))?;v_obj_64}]),c.list(&[D(178.0),{let v_obj_65=c.obj(&[]);c.set(v_obj_65,S("model"),S("DeathAdder V3"))?;
c.copy(v_obj_65,c.load("m_razer_devices",super::m_razer_devices::init,"STANDARD")?)?;
c.set(v_obj_65,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_65,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_65,S("highRatePolling"),B(true))?;
c.set(v_obj_65,S("extendedPollingCommitTransactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?)?;v_obj_65}]),c.list(&[D(179.0),{let v_obj_66=c.obj(&[]);c.set(v_obj_66,S("model"),S("HyperPolling Wireless Dongle"))?;
c.copy(v_obj_66,c.load("m_razer_devices",super::m_razer_devices::init,"HYPERPOLLING_RECEIVER")?)?;
c.set(v_obj_66,S("transport"),S("viper-receiver"))?;
c.set(v_obj_66,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_66,S("vendorControlInterface"),B(true))?;
c.set(v_obj_66,S("extendedPollingCommitTransactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_FF")?)?;
c.set(v_obj_66,S("connectionLabel"),S("HyperPolling Wireless Dongle"))?;v_obj_66}]),c.list(&[D(150.0),{let v_obj_67=c.obj(&[]);c.set(v_obj_67,S("model"),S("Naga X"))?;
c.copy(v_obj_67,c.load("m_razer_devices",super::m_razer_devices::init,"INDEX3")?)?;
c.set(v_obj_67,S("maxDpi"),D(18000.0))?;
c.set(v_obj_67,S("buttonLayout"),S("naga12"))?;v_obj_67}]),c.list(&[D(153.0),{let v_obj_68=c.obj(&[]);c.set(v_obj_68,S("model"),S("Basilisk V3"))?;
c.copy(v_obj_68,c.load("m_razer_devices",super::m_razer_devices::init,"INDEX3")?)?;
c.set(v_obj_68,S("maxDpi"),D(26000.0))?;
c.set(v_obj_68,S("extendedMatrixLighting"),B(true))?;
c.set(v_obj_68,S("scrollWheelControl"),B(true))?;
c.set(v_obj_68,S("buttonLayout"),S("basiliskV3"))?;v_obj_68}]),c.list(&[D(203.0),{let v_obj_69=c.obj(&[]);c.set(v_obj_69,S("model"),S("Basilisk V3 35K"))?;
c.copy(v_obj_69,c.load("m_razer_devices",super::m_razer_devices::init,"INDEX3")?)?;
c.set(v_obj_69,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_69,S("extendedMatrixLighting"),B(true))?;
c.set(v_obj_69,S("scrollWheelControl"),B(true))?;
c.set(v_obj_69,S("buttonLayout"),S("basiliskV3"))?;v_obj_69}]),c.list(&[D(98.0),{let v_obj_70=c.obj(&[]);c.set(v_obj_70,S("model"),S("Atheris"))?;
c.copy(v_obj_70,c.load("m_razer_devices",super::m_razer_devices::init,"ATHERIS_RECEIVER")?)?;
c.set(v_obj_70,S("maxDpi"),D(7200.0))?;v_obj_70}]),c.list(&[D(148.0),{let v_obj_71=c.obj(&[]);c.set(v_obj_71,S("model"),S("Orochi V2"))?;
c.copy(v_obj_71,c.load("m_razer_devices",super::m_razer_devices::init,"ATHERIS_RECEIVER")?)?;
c.set(v_obj_71,S("maxDpi"),D(18000.0))?;
c.set(v_obj_71,S("buttonLayout"),S("standard6"))?;v_obj_71}]),c.list(&[D(224.0),{let v_obj_72=c.obj(&[]);c.set(v_obj_72,S("model"),S("Orochi V2 (2026)"))?;
c.copy(v_obj_72,c.load("m_razer_devices",super::m_razer_devices::init,"ATHERIS_RECEIVER")?)?;
c.set(v_obj_72,S("maxDpi"),D(18000.0))?;
c.set(v_obj_72,S("buttonLayout"),S("standard6"))?;v_obj_72}]),c.list(&[D(122.0),{let v_obj_73=c.obj(&[]);c.set(v_obj_73,S("model"),S("Viper Ultimate (Wired)"))?;
c.copy(v_obj_73,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRED")?)?;v_obj_73}]),c.list(&[D(123.0),{let v_obj_74=c.obj(&[]);c.set(v_obj_74,S("model"),S("Viper Ultimate"))?;
c.copy(v_obj_74,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRELESS")?)?;
c.set(v_obj_74,S("nativeOnly"),B(true))?;v_obj_74}]),c.list(&[D(124.0),{let v_obj_75=c.obj(&[]);c.set(v_obj_75,S("model"),S("DeathAdder V2 Pro (Wired)"))?;
c.copy(v_obj_75,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRED")?)?;v_obj_75}]),c.list(&[D(125.0),{let v_obj_76=c.obj(&[]);c.set(v_obj_76,S("model"),S("DeathAdder V2 Pro"))?;
c.copy(v_obj_76,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRELESS")?)?;
c.set(v_obj_76,S("highRatePolling"),B(false))?;v_obj_76}]),c.list(&[D(158.0),{let v_obj_77=c.obj(&[]);c.set(v_obj_77,S("model"),S("Viper Mini Signature Edition (Wired)"))?;
c.copy(v_obj_77,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRED")?)?;
c.set(v_obj_77,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;v_obj_77}]),c.list(&[D(159.0),{let v_obj_78=c.obj(&[]);c.set(v_obj_78,S("model"),S("Viper Mini Signature Edition"))?;
c.copy(v_obj_78,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRELESS")?)?;
c.set(v_obj_78,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_78,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;v_obj_78}]),c.list(&[D(184.0),{let v_obj_79=c.obj(&[]);c.set(v_obj_79,S("model"),S("Viper V3 HyperSpeed"))?;
c.copy(v_obj_79,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRELESS")?)?;
c.set(v_obj_79,S("highRatePolling"),B(false))?;
c.set(v_obj_79,S("liftOff"),B(true))?;
c.set(v_obj_79,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_79,S("buttonMapping"),B(true))?;
c.set(v_obj_79,S("verified"),B(true))?;v_obj_79}]),c.list(&[D(222.0),{let v_obj_80=c.obj(&[]);c.set(v_obj_80,S("model"),S("Viper V3 Pro SE (Wired)"))?;
c.copy(v_obj_80,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRED")?)?;
c.set(v_obj_80,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_80,S("vendorControlInterface"),B(true))?;v_obj_80}]),c.list(&[D(223.0),{let v_obj_81=c.obj(&[]);c.set(v_obj_81,S("model"),S("Viper V3 Pro SE"))?;
c.copy(v_obj_81,c.load("m_razer_devices",super::m_razer_devices::init,"VIPER_RECEIVER_WIRELESS")?)?;
c.set(v_obj_81,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_81,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?)?;
c.set(v_obj_81,S("highRatePolling"),B(false))?;
c.set(v_obj_81,S("vendorControlInterface"),B(true))?;v_obj_81}]),c.list(&[D(164.0),{let v_obj_82=c.obj(&[]);c.set(v_obj_82,S("model"),S("Mouse Dock Pro"))?;
c.copy(v_obj_82,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_82,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_82,S("probePollingRates"),B(true))?;
c.set(v_obj_82,S("connectionLabel"),S("Mouse Dock Pro"))?;
c.set(v_obj_82,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_1K")?)?;
c.set(v_obj_82,S("highRatePolling"),B(true))?;
c.set(v_obj_82,S("verified"),B(true))?;v_obj_82}]),c.list(&[D(111.0),{let v_obj_83=c.obj(&[]);c.set(v_obj_83,S("model"),S("Lancehead Wireless"))?;
c.copy(v_obj_83,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_83,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_83}]),c.list(&[D(112.0),{let v_obj_84=c.obj(&[]);c.set(v_obj_84,S("model"),S("Lancehead Wireless (Wired)"))?;
c.copy(v_obj_84,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_84,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_84}]),c.list(&[D(114.0),{let v_obj_85=c.obj(&[]);c.set(v_obj_85,S("model"),S("Mamba Wireless"))?;
c.copy(v_obj_85,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_85,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_85}]),c.list(&[D(115.0),{let v_obj_86=c.obj(&[]);c.set(v_obj_86,S("model"),S("Mamba Wireless (Wired)"))?;
c.copy(v_obj_86,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_86,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_86}]),c.list(&[D(119.0),{let v_obj_87=c.obj(&[]);c.set(v_obj_87,S("model"),S("Pro Click"))?;
c.copy(v_obj_87,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_87,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_87}]),c.list(&[D(128.0),{let v_obj_88=c.obj(&[]);c.set(v_obj_88,S("model"),S("Pro Click (Wired)"))?;
c.copy(v_obj_88,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_88,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_88}]),c.list(&[D(131.0),{let v_obj_89=c.obj(&[]);c.set(v_obj_89,S("model"),S("Basilisk X HyperSpeed"))?;
c.copy(v_obj_89,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_89,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_CHROMA")?)?;v_obj_89}]),c.list(&[D(134.0),{let v_obj_90=c.obj(&[]);c.set(v_obj_90,S("model"),S("Basilisk Ultimate (Wired)"))?;
c.copy(v_obj_90,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;v_obj_90}]),c.list(&[D(136.0),{let v_obj_91=c.obj(&[]);c.set(v_obj_91,S("model"),S("Basilisk Ultimate"))?;
c.copy(v_obj_91,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;v_obj_91}]),c.list(&[D(143.0),{let v_obj_92=c.obj(&[]);c.set(v_obj_92,S("model"),S("Naga Pro (Wired)"))?;
c.copy(v_obj_92,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;v_obj_92}]),c.list(&[D(144.0),{let v_obj_93=c.obj(&[]);c.set(v_obj_93,S("model"),S("Naga Pro"))?;
c.copy(v_obj_93,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;v_obj_93}]),c.list(&[D(154.0),{let v_obj_94=c.obj(&[]);c.set(v_obj_94,S("model"),S("Pro Click Mini"))?;
c.copy(v_obj_94,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_94,S("maxDpi"),D(12000.0))?;v_obj_94}]),c.list(&[D(156.0),{let v_obj_95=c.obj(&[]);c.set(v_obj_95,S("model"),S("DeathAdder V2 X HyperSpeed"))?;
c.copy(v_obj_95,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_95,S("maxDpi"),D(14000.0))?;v_obj_95}]),c.list(&[D(167.0),{let v_obj_96=c.obj(&[]);c.set(v_obj_96,S("model"),S("Naga V2 Pro (Wired)"))?;
c.copy(v_obj_96,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_96,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_96,S("buttonLayout"),S("naga12"))?;
c.set(v_obj_96,S("verified"),B(true))?;v_obj_96}]),c.list(&[D(168.0),{let v_obj_97=c.obj(&[]);c.set(v_obj_97,S("model"),S("Naga V2 Pro"))?;
c.copy(v_obj_97,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_97,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_97,S("buttonLayout"),S("naga12"))?;
c.set(v_obj_97,S("verified"),B(true))?;v_obj_97}]),c.list(&[D(231.0),{let v_obj_98=c.obj(&[]);c.set(v_obj_98,S("model"),S("Naga V3 Pro (Wired)"))?;
c.copy(v_obj_98,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_98,S("maxDpi"),D(50000.0))?;v_obj_98}]),c.list(&[D(232.0),{let v_obj_99=c.obj(&[]);c.set(v_obj_99,S("model"),S("Naga V3 Pro"))?;
c.copy(v_obj_99,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_99,S("maxDpi"),D(50000.0))?;v_obj_99}]),c.list(&[D(170.0),{let v_obj_100=c.obj(&[]);c.set(v_obj_100,S("model"),S("Basilisk V3 Pro (Wired)"))?;
c.copy(v_obj_100,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_100,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_100,S("scrollWheelControl"),B(true))?;
c.set(v_obj_100,S("buttonLayout"),S("basiliskV3"))?;v_obj_100}]),c.list(&[D(171.0),{let v_obj_101=c.obj(&[]);c.set(v_obj_101,S("model"),S("Basilisk V3 Pro"))?;
c.copy(v_obj_101,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_101,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_101,S("scrollWheelControl"),B(true))?;
c.set(v_obj_101,S("buttonLayout"),S("basiliskV3"))?;v_obj_101}]),c.list(&[D(175.0),{let v_obj_102=c.obj(&[]);c.set(v_obj_102,S("model"),S("Cobra Pro (Wired)"))?;
c.copy(v_obj_102,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_102,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_102,S("buttonLayout"),S("standard6"))?;v_obj_102}]),c.list(&[D(176.0),{let v_obj_103=c.obj(&[]);c.set(v_obj_103,S("model"),S("Cobra Pro"))?;
c.copy(v_obj_103,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_103,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_103,S("buttonLayout"),S("standard6"))?;v_obj_103}]),c.list(&[D(218.0),{let v_obj_104=c.obj(&[]);c.set(v_obj_104,S("model"),S("Cobra HyperSpeed (Wired)"))?;
c.copy(v_obj_104,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_104,S("maxDpi"),D(26000.0))?;
c.set(v_obj_104,S("buttonLayout"),S("standard6"))?;v_obj_104}]),c.list(&[D(219.0),{let v_obj_105=c.obj(&[]);c.set(v_obj_105,S("model"),S("Cobra HyperSpeed"))?;
c.copy(v_obj_105,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_105,S("maxDpi"),D(26000.0))?;
c.set(v_obj_105,S("buttonLayout"),S("standard6"))?;v_obj_105}]),c.list(&[D(180.0),{let v_obj_106=c.obj(&[]);c.set(v_obj_106,S("model"),S("Naga V2 HyperSpeed"))?;
c.copy(v_obj_106,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_106,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_106,S("buttonLayout"),S("naga12"))?;
c.set(v_obj_106,S("verified"),B(true))?;v_obj_106}]),c.list(&[D(182.0),{let v_obj_107=c.obj(&[]);c.set(v_obj_107,S("model"),S("DeathAdder V3 Pro (Wired)"))?;
c.copy(v_obj_107,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_107,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_107,S("buttonLayout"),S("standard5"))?;
c.set(v_obj_107,S("verified"),B(true))?;v_obj_107}]),c.list(&[D(183.0),{let v_obj_108=c.obj(&[]);c.set(v_obj_108,S("model"),S("DeathAdder V3 Pro"))?;
c.copy(v_obj_108,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_108,S("highRatePolling"),B(false))?;
c.set(v_obj_108,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_108,S("buttonLayout"),S("standard5"))?;
c.set(v_obj_108,S("verified"),B(true))?;v_obj_108}]),c.list(&[D(185.0),{let v_obj_109=c.obj(&[]);c.set(v_obj_109,S("model"),S("Basilisk V3 X HyperSpeed"))?;
c.copy(v_obj_109,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_109,S("maxDpi"),D(18000.0))?;
c.set(v_obj_109,S("buttonLayout"),S("basilisk"))?;v_obj_109}]),c.list(&[D(190.0),{let v_obj_110=c.obj(&[]);c.set(v_obj_110,S("model"),S("DeathAdder V4 Pro (Wired)"))?;
c.copy(v_obj_110,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_110,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_110,S("highRatePolling"),B(true))?;
c.set(v_obj_110,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_DEATHADDER_V4_PRO")?)?;
c.set(v_obj_110,S("buttonLayout"),S("standard5"))?;v_obj_110}]),c.list(&[D(191.0),{let v_obj_111=c.obj(&[]);c.set(v_obj_111,S("model"),S("DeathAdder V4 Pro"))?;
c.copy(v_obj_111,c.load("m_razer_devices",super::m_razer_devices::init,"HYPERPOLLING_RECEIVER")?)?;
c.set(v_obj_111,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_DEATHADDER_V4_PRO")?)?;
c.set(v_obj_111,S("buttonLayout"),S("standard5"))?;v_obj_111}]),c.list(&[D(239.0),{let v_obj_112=c.obj(&[]);c.set(v_obj_112,S("model"),S("DeathAdder V4 Pro Carbon Fiber Edition (Wired)"))?;
c.copy(v_obj_112,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_112,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_112,S("highRatePolling"),B(true))?;
c.set(v_obj_112,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_DEATHADDER_V4_PRO")?)?;
c.set(v_obj_112,S("buttonLayout"),S("standard5"))?;v_obj_112}]),c.list(&[D(240.0),{let v_obj_113=c.obj(&[]);c.set(v_obj_113,S("model"),S("DeathAdder V4 Pro Carbon Fiber Edition"))?;
c.copy(v_obj_113,c.load("m_razer_devices",super::m_razer_devices::init,"HYPERPOLLING_RECEIVER")?)?;
c.set(v_obj_113,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_DEATHADDER_V4_PRO")?)?;
c.set(v_obj_113,S("buttonLayout"),S("standard5"))?;v_obj_113}]),c.list(&[D(194.0),{let v_obj_114=c.obj(&[]);c.set(v_obj_114,S("model"),S("DeathAdder V3 Pro (Wired)"))?;
c.copy(v_obj_114,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_114,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_114,S("buttonLayout"),S("standard5"))?;v_obj_114}]),c.list(&[D(195.0),{let v_obj_115=c.obj(&[]);c.set(v_obj_115,S("model"),S("DeathAdder V3 Pro"))?;
c.copy(v_obj_115,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_RECEIVER")?)?;
c.set(v_obj_115,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_115,S("buttonLayout"),S("standard5"))?;v_obj_115}]),c.list(&[D(196.0),{let v_obj_116=c.obj(&[]);c.set(v_obj_116,S("model"),S("DeathAdder V3 HyperSpeed (Wired)"))?;
c.copy(v_obj_116,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_116,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_116,S("buttonLayout"),S("standard5"))?;v_obj_116}]),c.list(&[D(197.0),{let v_obj_117=c.obj(&[]);c.set(v_obj_117,S("model"),S("DeathAdder V3 HyperSpeed"))?;
c.copy(v_obj_117,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_117,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO")?)?;
c.set(v_obj_117,S("buttonLayout"),S("standard5"))?;v_obj_117}]),c.list(&[D(199.0),{let v_obj_118=c.obj(&[]);c.set(v_obj_118,S("model"),S("Pro Click V2 Vertical Edition (Wired)"))?;
c.copy(v_obj_118,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;v_obj_118}]),c.list(&[D(200.0),{let v_obj_119=c.obj(&[]);c.set(v_obj_119,S("model"),S("Pro Click V2 Vertical Edition"))?;
c.copy(v_obj_119,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;v_obj_119}]),c.list(&[D(204.0),{let v_obj_120=c.obj(&[]);c.set(v_obj_120,S("model"),S("Basilisk V3 Pro 35K (Wired)"))?;
c.copy(v_obj_120,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_120,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_120,S("scrollWheelControl"),B(true))?;
c.set(v_obj_120,S("buttonLayout"),S("basiliskV3"))?;v_obj_120}]),c.list(&[D(205.0),{let v_obj_121=c.obj(&[]);c.set(v_obj_121,S("model"),S("Basilisk V3 Pro 35K"))?;
c.copy(v_obj_121,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_121,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_121,S("scrollWheelControl"),B(true))?;
c.set(v_obj_121,S("buttonLayout"),S("basiliskV3"))?;v_obj_121}]),c.list(&[D(208.0),{let v_obj_122=c.obj(&[]);c.set(v_obj_122,S("model"),S("Pro Click V2 (Wired)"))?;
c.copy(v_obj_122,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;v_obj_122}]),c.list(&[D(209.0),{let v_obj_123=c.obj(&[]);c.set(v_obj_123,S("model"),S("Pro Click V2"))?;
c.copy(v_obj_123,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;v_obj_123}]),c.list(&[D(211.0),{let v_obj_124=c.obj(&[]);c.set(v_obj_124,S("model"),S("Basilisk Mobile (Wired)"))?;
c.copy(v_obj_124,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_124,S("maxDpi"),D(18000.0))?;
c.set(v_obj_124,S("buttonLayout"),S("basilisk"))?;v_obj_124}]),c.list(&[D(212.0),{let v_obj_125=c.obj(&[]);c.set(v_obj_125,S("model"),S("Basilisk Mobile"))?;
c.copy(v_obj_125,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_125,S("maxDpi"),D(18000.0))?;
c.set(v_obj_125,S("buttonLayout"),S("basilisk"))?;v_obj_125}]),c.list(&[D(214.0),{let v_obj_126=c.obj(&[]);c.set(v_obj_126,S("model"),S("Basilisk V3 Pro 35K Phantom Green (Wired)"))?;
c.copy(v_obj_126,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_126,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_126,S("scrollWheelControl"),B(true))?;
c.set(v_obj_126,S("buttonLayout"),S("basiliskV3"))?;v_obj_126}]),c.list(&[D(215.0),{let v_obj_127=c.obj(&[]);c.set(v_obj_127,S("model"),S("Basilisk V3 Pro 35K Phantom Green"))?;
c.copy(v_obj_127,c.load("m_razer_devices",super::m_razer_devices::init,"LEGACY_RECEIVER")?)?;
c.set(v_obj_127,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_35K")?)?;
c.set(v_obj_127,S("scrollWheelControl"),B(true))?;
c.set(v_obj_127,S("buttonLayout"),S("basiliskV3"))?;v_obj_127}]),c.list(&[D(226.0),{let v_obj_128=c.obj(&[]);c.set(v_obj_128,S("model"),S("Basilisk V4 Pro"))?;
c.copy(v_obj_128,c.load("m_razer_devices",super::m_razer_devices::init,"MODERN_WIRED")?)?;
c.set(v_obj_128,S("pollingRates"),c.load("m_razer_devices",super::m_razer_devices::init,"RATES_8K")?)?;
c.set(v_obj_128,S("highRatePolling"),B(true))?;
c.set(v_obj_128,S("extendedPollingCommitTransactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?)?;
c.set(v_obj_128,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_50K")?)?;
c.set(v_obj_128,S("consumerControlInterface"),B(true))?;
c.set(v_obj_128,S("activeProfileStorage"),B(true))?;
c.set(v_obj_128,S("dpiViaStages"),B(true))?;
c.set(v_obj_128,S("scrollWheelControl"),B(true))?;
c.set(v_obj_128,S("scrollModeV2"),B(true))?;
c.set(v_obj_128,S("extendedMatrixLighting"),B(true))?;
c.set(v_obj_128,S("underglowLighting"),B(true))?;
c.set(v_obj_128,S("extendedCustomFrameLedCount"),D(7.0))?;
c.set(v_obj_128,S("liftOff"),B(true))?;
c.set(v_obj_128,S("asymmetricLiftOff"),B(true))?;
c.set(v_obj_128,S("angleTuning"),B(true))?;
c.set(v_obj_128,S("dynamicSensitivity"),B(true))?;
c.set(v_obj_128,S("buttonLayout"),S("basiliskV4Pro"))?;
c.set(v_obj_128,S("verified"),B(true))?;v_obj_128}]),c.list(&[D(227.0),{let v_obj_129=c.obj(&[]);c.set(v_obj_129,S("model"),S("Basilisk V4 Pro"))?;
c.copy(v_obj_129,c.load("m_razer_devices",super::m_razer_devices::init,"HYPERPOLLING_RECEIVER")?)?;
c.set(v_obj_129,S("extendedPollingCommitTransactionId"),c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?)?;
c.set(v_obj_129,S("maxDpi"),c.load("m_razer_devices",super::m_razer_devices::init,"DPI_FOCUS_PRO_50K")?)?;
c.set(v_obj_129,S("consumerControlInterface"),B(true))?;
c.set(v_obj_129,S("activeProfileStorage"),B(true))?;
c.set(v_obj_129,S("dpiViaStages"),B(true))?;
c.set(v_obj_129,S("scrollWheelControl"),B(true))?;
c.set(v_obj_129,S("scrollModeV2"),B(true))?;
c.set(v_obj_129,S("extendedMatrixLighting"),B(true))?;
c.set(v_obj_129,S("underglowLighting"),B(true))?;
c.set(v_obj_129,S("extendedCustomFrameLedCount"),D(7.0))?;
c.set(v_obj_129,S("liftOff"),B(true))?;
c.set(v_obj_129,S("asymmetricLiftOff"),B(true))?;
c.set(v_obj_129,S("angleTuning"),B(true))?;
c.set(v_obj_129,S("dynamicSensitivity"),B(true))?;
c.set(v_obj_129,S("buttonLayout"),S("basiliskV4Pro"))?;
c.set(v_obj_129,S("verified"),B(true))?;v_obj_129}])]));
c.define("m_razer_devices","RAZER_PRODUCTS",c.new_(c.global("Map"),&[c.method(c.load("m_razer_devices",super::m_razer_devices::init,"PRODUCT_DEFINITIONS")?,S("map"),&[c.func(v_callback_130,false,Some(this),&[])])?])?);
c.define("m_razer_devices","RAZER_PRODUCT_IDS",c.list(&{let mut v_v_135=Vec::new();v_v_135.extend(c.items(c.method(c.load("m_razer_devices",super::m_razer_devices::init,"RAZER_PRODUCTS")?,S("keys"),&[])?)?);v_v_135}));
Ok(U)
}
// transactionIdFor @ 124
fn v_transactionIdFor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_2=Cell::new(U);
store(&v_productId_2,arg(args,0));
{

if c.truth(c.method(c.load("m_razer_devices",super::m_razer_devices::init,"TRANSACTION_3F")?,S("includes"),&[v_productId_2.get()])?){return Ok(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_3F")?);}
if c.truth(c.method(c.load("m_razer_devices",super::m_razer_devices::init,"TRANSACTION_1F")?,S("includes"),&[v_productId_2.get()])?){return Ok(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_1F")?);}
return Ok(c.load("m_razer_codec",super::m_razer_codec::init,"RAZER_TRANSACTION_ID_FF")?);
}
Ok(U)
}
// callback @ 635
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_productId_131=Cell::new(U);
let v_product_132=Cell::new(U);
let v_v_133=arg(args,0);store(&v_productId_131,c.get(v_v_133,D(0.0))?);store(&v_product_132,c.get(v_v_133,D(1.0))?);
Ok(c.list(&[v_productId_131.get(),{let v_obj_134=c.obj(&[]);c.copy(v_obj_134,v_product_132.get())?;
c.set(v_obj_134,S("transactionId"),c.call(c.load("m_razer_devices",super::m_razer_devices::init,"transactionIdFor")?,U,&[v_productId_131.get()])?)?;v_obj_134}]))
}
