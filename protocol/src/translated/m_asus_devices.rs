// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// asus/devices.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_asus_devices","GLADIUS_II_MODES",c.obj(&[(S("Static"),D(0.0)),
(S("Breathing single"),D(1.0)),
(S("Cycling"),D(2.0)),
(S("Spectrum"),D(3.0)),
(S("Reactive"),D(4.0)),
(S("Wave"),D(5.0))]));
c.define("m_asus_devices","TUF_MODES",c.obj(&[(S("Static"),D(0.0)),
(S("Breathing single"),D(1.0)),
(S("Cycling"),D(2.0)),
(S("Reactive"),D(3.0))]));
c.define("m_asus_devices","MODERN_MODES",c.obj(&[(S("Static"),D(0.0)),
(S("Breathing single"),D(1.0)),
(S("Cycling"),D(2.0)),
(S("Reactive"),D(4.0))]));
c.define("m_asus_devices","HARPE_ACE_MINI_MODES",{let v_obj_1=c.obj(&[]);c.copy(v_obj_1,c.load("m_asus_devices",super::m_asus_devices::init,"MODERN_MODES")?)?;
c.set(v_obj_1,S("Battery"),D(6.0))?;
c.set(v_obj_1,S("Off"),D(240.0))?;v_obj_1});
c.define("m_asus_devices","GLADIUS_III_AIMPOINT_MODES",{let v_obj_2=c.obj(&[]);c.copy(v_obj_2,c.load("m_asus_devices",super::m_asus_devices::init,"MODERN_MODES")?)?;
c.set(v_obj_2,S("Battery"),D(6.0))?;v_obj_2});
c.define("m_asus_devices","HARPE_ACE_AIM_LAB",c.obj(&[(S("name"),S("ROG Harpe Ace Aim Lab Edition")),
(S("dpiStages"),D(4.0)),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(36000.0)),
(S("dpiStep"),D(50.0)),
(S("dpiXY"),B(true)),
(S("dpiColors"),B(true)),
(S("profiles"),D(5.0)),
(S("debounce"),B(true)),
(S("liftOff"),B(true)),
(S("battery"),B(true)),
(S("zones"),c.list(&[S("Scroll wheel")])),
(S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"MODERN_MODES")?),
(S("brightnessMax"),D(100.0)),
(S("verified"),B(false))]));
c.define("m_asus_devices","HARPE_ACE_MINI",{let v_obj_3=c.obj(&[]);c.copy(v_obj_3,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_AIM_LAB")?)?;
c.set(v_obj_3,S("name"),S("ROG Harpe Ace Mini"))?;
c.set(v_obj_3,S("maxDpi"),D(42000.0))?;
c.set(v_obj_3,S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_MINI_MODES")?)?;
c.set(v_obj_3,S("lightingSync"),B(true))?;
c.set(v_obj_3,S("powerConfig"),B(true))?;
c.set(v_obj_3,S("angleTuning"),B(true))?;
c.set(v_obj_3,S("surfaceCalibration"),B(true))?;
c.set(v_obj_3,S("buttonMapping"),B(true))?;
c.set(v_obj_3,S("firmwareVersion"),B(true))?;
c.set(v_obj_3,S("factoryReset"),B(true))?;
c.set(v_obj_3,S("debounce"),B(false))?;v_obj_3});
c.define("m_asus_devices","TUF_M5",c.obj(&[(S("name"),S("TUF Gaming M5")),
(S("wireless"),B(false)),
(S("dpiStages"),D(2.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(6200.0)),
(S("dpiStep"),D(100.0)),
(S("profiles"),D(3.0)),
(S("debounce"),B(true)),
(S("liftOff"),B(false)),
(S("battery"),B(false)),
(S("zones"),c.list(&[S("Logo")])),
(S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"TUF_MODES")?),
(S("brightnessMax"),D(4.0)),
(S("verified"),B(false))]));
c.define("m_asus_devices","ASUS_MICE",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(6213.0),c.obj(&[(S("name"),S("ROG Gladius II")),
(S("wireless"),B(false)),
(S("dpiStages"),D(2.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(12000.0)),
(S("dpiStep"),D(100.0)),
(S("profiles"),D(3.0)),
(S("debounce"),B(true)),
(S("liftOff"),B(true)),
(S("battery"),B(false)),
(S("zones"),c.list(&[S("Logo"),S("Scroll wheel"),S("Underglow")])),
(S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"GLADIUS_II_MODES")?),
(S("brightnessMax"),D(4.0)),
(S("lightingAllZones"),B(true)),
(S("verified"),B(true))])]),c.list(&[D(6365.0),{let v_obj_4=c.obj(&[]);c.copy(v_obj_4,c.load("m_asus_devices",super::m_asus_devices::init,"TUF_M5")?)?;
c.set(v_obj_4,S("name"),S("ROG Gladius II Core"))?;
c.set(v_obj_4,S("profiles"),D(1.0))?;
c.set(v_obj_4,S("zones"),c.list(&[S("Logo"),S("Scroll wheel")]))?;v_obj_4}]),c.list(&[D(6296.0),c.load("m_asus_devices",super::m_asus_devices::init,"TUF_M5")?]),c.list(&[D(6416.0),c.obj(&[(S("name"),S("TUF Gaming M3")),
(S("wireless"),B(false)),
(S("dpiStages"),D(4.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(7000.0)),
(S("dpiStep"),D(100.0)),
(S("profiles"),D(1.0)),
(S("debounce"),B(true)),
(S("liftOff"),B(false)),
(S("battery"),B(false)),
(S("zones"),c.list(&[S("Logo")])),
(S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"TUF_MODES")?),
(S("brightnessMax"),D(4.0)),
(S("verified"),B(false))])]),c.list(&[D(6792.0),c.obj(&[(S("name"),S("ROG Strix Impact III")),
(S("wireless"),B(false)),
(S("dpiStages"),D(4.0)),
(S("minDpi"),D(100.0)),
(S("maxDpi"),D(12000.0)),
(S("dpiStep"),D(50.0)),
(S("profiles"),D(3.0)),
(S("debounce"),B(false)),
(S("liftOff"),B(false)),
(S("battery"),B(false)),
(S("zones"),c.list(&[S("Logo"),S("Scroll wheel")])),
(S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"MODERN_MODES")?),
(S("brightnessMax"),D(100.0)),
(S("verified"),B(false))])]),c.list(&[D(6802.0),{let v_obj_5=c.obj(&[]);c.copy(v_obj_5,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_AIM_LAB")?)?;
c.set(v_obj_5,S("wireless"),B(false))?;v_obj_5}]),c.list(&[D(6804.0),{let v_obj_6=c.obj(&[]);c.copy(v_obj_6,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_AIM_LAB")?)?;
c.set(v_obj_6,S("wireless"),B(true))?;v_obj_6}]),c.list(&[D(6768.0),{let v_obj_7=c.obj(&[]);c.copy(v_obj_7,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_AIM_LAB")?)?;
c.set(v_obj_7,S("name"),S("ROG Gladius III Wireless AimPoint"))?;
c.set(v_obj_7,S("wireless"),B(false))?;
c.set(v_obj_7,S("zones"),c.list(&[S("Logo")]))?;
c.set(v_obj_7,S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"GLADIUS_III_AIMPOINT_MODES")?)?;
c.set(v_obj_7,S("verified"),B(false))?;v_obj_7}]),c.list(&[D(6770.0),{let v_obj_8=c.obj(&[]);c.copy(v_obj_8,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_AIM_LAB")?)?;
c.set(v_obj_8,S("name"),S("ROG Gladius III Wireless AimPoint"))?;
c.set(v_obj_8,S("wireless"),B(true))?;
c.set(v_obj_8,S("zones"),c.list(&[S("Logo")]))?;
c.set(v_obj_8,S("lightingModes"),c.load("m_asus_devices",super::m_asus_devices::init,"GLADIUS_III_AIMPOINT_MODES")?)?;
c.set(v_obj_8,S("verified"),B(false))?;v_obj_8}]),c.list(&[D(7011.0),{let v_obj_9=c.obj(&[]);c.copy(v_obj_9,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_MINI")?)?;
c.set(v_obj_9,S("wireless"),B(false))?;
c.set(v_obj_9,S("verified"),B(true))?;v_obj_9}]),c.list(&[D(7013.0),{let v_obj_10=c.obj(&[]);c.copy(v_obj_10,c.load("m_asus_devices",super::m_asus_devices::init,"HARPE_ACE_MINI")?)?;
c.set(v_obj_10,S("wireless"),B(true))?;
c.set(v_obj_10,S("verified"),B(true))?;v_obj_10}])])])?);
c.define("m_asus_devices","ASUS_PRODUCT_IDS",c.list(&{let mut v_v_11=Vec::new();v_v_11.extend(c.items(c.method(c.load("m_asus_devices",super::m_asus_devices::init,"ASUS_MICE")?,S("keys"),&[])?)?);v_v_11}));
Ok(U)
}
