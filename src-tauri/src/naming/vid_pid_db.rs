use crate::model::DeviceCategory;

#[derive(Debug, Clone, Copy)]
pub struct KnownProduct {
    pub manufacturer: &'static str,
    pub product: &'static str,
    pub category: DeviceCategory,
}

/// Curated local VID/PID lookup table for flight/sim, sim-racing, gaming mice/keyboards, and gamepads.
pub fn lookup_vid_pid(vid: u16, pid: u16) -> Option<KnownProduct> {
    let entry = match (vid, pid) {
        // --- VKB Sim (0x231D) ---
        (0x231D, 0x0125) | (0x231D, 0x0126) => ("VKBsim", "VKBsim Gunfighter Mk.III/IV", DeviceCategory::FlightStick),
        (0x231D, 0x0127) => ("VKBsim", "VKBsim Gunfighter Modern Combat", DeviceCategory::FlightStick),
        (0x231D, 0x0200) | (0x231D, 0x0201) => ("VKBsim", "VKBsim Gladiator NXT EVO", DeviceCategory::FlightStick),
        (0x231D, 0x0204) | (0x231D, 0x0205) => ("VKBsim", "VKBsim Gladiator NXT EVO Omni", DeviceCategory::Throttle),
        (0x231D, 0x0212) | (0x231D, 0x0213) => ("VKBsim", "VKBsim Gladiator NXT F-14", DeviceCategory::FlightStick),
        (0x231D, 0x0220) | (0x231D, 0x0221) => ("VKBsim", "VKBsim Gladiator NXT KG12", DeviceCategory::FlightStick),
        (0x231D, 0x011F) => ("VKBsim", "VKBsim T-Rudder Mk.IV/V", DeviceCategory::RudderPedals),
        (0x231D, 0x012A) | (0x231D, 0x012B) => ("VKBsim", "VKBsim STECS Throttle", DeviceCategory::Throttle),
        (0x231D, 0x012C) => ("VKBsim", "VKBsim STECS Mini Plus", DeviceCategory::Throttle),
        (0x231D, 0x012D) => ("VKBsim", "VKBsim STECS Max", DeviceCategory::Throttle),
        (0x231D, 0x2201) => ("VKBsim", "VKBsim GNX SEM/THQ Module", DeviceCategory::Throttle),

        // --- Virpil Controls (0x3344) ---
        (0x3344, 0x0194) | (0x3344, 0x8194) => ("Virpil Controls", "VPC MongoosT-50CM3 Throttle", DeviceCategory::Throttle),
        (0x3344, 0x40CC) | (0x3344, 0x43F5) => ("Virpil Controls", "VPC WarBRD-D + Constellation ALPHA", DeviceCategory::FlightStick),
        (0x3344, 0x01F8) | (0x3344, 0x81F8) => ("Virpil Controls", "VPC Constellation ALPHA Prime", DeviceCategory::FlightStick),
        (0x3344, 0x025B) | (0x3344, 0x825B) => ("Virpil Controls", "VPC Control Panel #2 (SharKa-50)", DeviceCategory::GenericHid),
        (0x3344, 0x01F4) => ("Virpil Controls", "VPC ACE Interceptor Pedals", DeviceCategory::RudderPedals),
        (0x3344, 0x01F6) => ("Virpil Controls", "VPC ACE Flight Pedals", DeviceCategory::RudderPedals),
        (0x3344, 0x0258) => ("Virpil Controls", "VPC Rotor TCS Plus Collective", DeviceCategory::Throttle),

        // --- WinWing (0x4098) ---
        (0x4098, 0xBE62) => ("WinWing", "WinWing Orion2 Throttle Base II + F-15EX", DeviceCategory::Throttle),
        (0x4098, 0xBE68) => ("WinWing", "WinWing Orion2 Throttle Base II + F-18", DeviceCategory::Throttle),
        (0x4098, 0xBEA8) => ("WinWing", "WinWing Orion2 Joystick Base + F-16EX", DeviceCategory::FlightStick),
        (0x4098, 0xBEAA) => ("WinWing", "WinWing Orion2 Joystick Base + F-18", DeviceCategory::FlightStick),
        (0x4098, 0xBF01) => ("WinWing", "WinWing Super Taurus Throttle", DeviceCategory::Throttle),
        (0x4098, 0xBF02) => ("WinWing", "WinWing Super Libra Stick", DeviceCategory::FlightStick),
        (0x4098, 0xBF05) => ("WinWing", "WinWing F-16EX ICP", DeviceCategory::GenericHid),
        (0x4098, 0xBF06) => ("WinWing", "WinWing UFC1 + HUD1", DeviceCategory::GenericHid),
        (0x4098, 0xBFA2) | (0x4098, 0xBFA3) | (0x4098, 0xBFA4) => ("WinWing", "WinWing MFD Panel", DeviceCategory::GenericHid),
        (0x4098, 0xBC27) => ("WinWing", "WinWing URSA MINOR Fighter Stick", DeviceCategory::FlightStick),
        (0x4098, 0xBC28) => ("WinWing", "WinWing URSA MINOR Airline Stick", DeviceCategory::FlightStick),
        (0x4098, 0xBEF0) => ("WinWing", "WinWing Skywalker Metal Rudder Pedals", DeviceCategory::RudderPedals),

        // --- Thrustmaster (0x044F) ---
        (0x044F, 0x0402) => ("Thrustmaster", "HOTAS Warthog Joystick", DeviceCategory::FlightStick),
        (0x044F, 0x0404) => ("Thrustmaster", "HOTAS Warthog Throttle", DeviceCategory::Throttle),
        (0x044F, 0x0412) => ("Thrustmaster", "Viper TQS Throttle", DeviceCategory::Throttle),
        (0x044F, 0xB10A) => ("Thrustmaster", "T.16000M FCS Joystick", DeviceCategory::FlightStick),
        (0x044F, 0xB687) => ("Thrustmaster", "TWCS Throttle", DeviceCategory::Throttle),
        (0x044F, 0xB679) => ("Thrustmaster", "T.Flight Rudder Pedals", DeviceCategory::RudderPedals),
        (0x044F, 0xB68F) => ("Thrustmaster", "TPR Pendular Rudder Pedals", DeviceCategory::RudderPedals),
        (0x044F, 0xB351) => ("Thrustmaster", "F-16 MFD Cougar #1", DeviceCategory::GenericHid),
        (0x044F, 0xB352) => ("Thrustmaster", "F-16 MFD Cougar #2", DeviceCategory::GenericHid),
        (0x044F, 0x0405) | (0x044F, 0x0406) => ("Thrustmaster", "TCA Sidestick Airbus", DeviceCategory::FlightStick),
        (0x044F, 0x0407) | (0x044F, 0x0408) => ("Thrustmaster", "TCA Quadrant Airbus", DeviceCategory::Throttle),
        (0x044F, 0xB66E) => ("Thrustmaster", "T300RS Racing Wheel", DeviceCategory::RacingWheel),
        (0x044F, 0xB696) => ("Thrustmaster", "T248 Racing Wheel", DeviceCategory::RacingWheel),
        (0x044F, 0xB69B) => ("Thrustmaster", "T818 Direct Drive Wheel", DeviceCategory::RacingWheel),
        (0x044F, 0xB371) => ("Thrustmaster", "T-LCM Pedals", DeviceCategory::RudderPedals),

        // --- MFG / CH / Saitek / Honeycomb / Turtle Beach / Elgato ---
        (0x16D0, 0x0A38) => ("MFG", "MFG Crosswind Rudder Pedals", DeviceCategory::RudderPedals),
        (0x068E, 0x00F3) => ("CH Products", "CH Fighterstick USB", DeviceCategory::FlightStick),
        (0x068E, 0x00F1) => ("CH Products", "CH Pro Throttle USB", DeviceCategory::Throttle),
        (0x068E, 0x00F2) => ("CH Products", "CH Pro Pedals USB", DeviceCategory::RudderPedals),
        (0x06A3, 0x0762) => ("Saitek", "Saitek X52 Pro Flight Control", DeviceCategory::FlightStick),
        (0x06A3, 0x075C) => ("Saitek", "Saitek X52 Flight Control", DeviceCategory::FlightStick),
        (0x06A3, 0x0763) => ("Saitek", "Saitek Pro Flight Rudder Pedals", DeviceCategory::RudderPedals),
        (0x294B, 0x1900) => ("Honeycomb", "Honeycomb Alpha Flight Controls", DeviceCategory::FlightStick),
        (0x294B, 0x1901) => ("Honeycomb", "Honeycomb Bravo Throttle Quadrant", DeviceCategory::Throttle),
        (0x10F5, 0x7005) => ("Turtle Beach", "VelocityOne Flight", DeviceCategory::FlightStick),
        (0x10F5, 0x7006) => ("Turtle Beach", "VelocityOne Rudder", DeviceCategory::RudderPedals),
        (0x0FD9, 0x0060) | (0x0FD9, 0x006D) | (0x0FD9, 0x0080) => ("Elgato", "Elgato Stream Deck", DeviceCategory::GenericHid),

        // --- Sim Racing: Fanatec (0x0EB7), Moza (0x346E), Heusinkveld (0x30B7), Asetek (0x2433) ---
        (0x0EB7, 0x0020) => ("Fanatec", "Fanatec CSL DD Wheel Base", DeviceCategory::RacingWheel),
        (0x0EB7, 0x0024) => ("Fanatec", "Fanatec ClubSport DD/DD+ Wheel Base", DeviceCategory::RacingWheel),
        (0x0EB7, 0x0004) => ("Fanatec", "Fanatec ClubSport Wheel Base V2.5", DeviceCategory::RacingWheel),
        (0x0EB7, 0x0006) => ("Fanatec", "Fanatec Podium DD1 Wheel Base", DeviceCategory::RacingWheel),
        (0x0EB7, 0x0007) => ("Fanatec", "Fanatec Podium DD2 Wheel Base", DeviceCategory::RacingWheel),
        (0x0EB7, 0x183B) => ("Fanatec", "Fanatec ClubSport Pedals V3", DeviceCategory::RudderPedals),
        (0x346E, 0x0002) => ("Moza Racing", "MOZA R9 Wheel Base", DeviceCategory::RacingWheel),
        (0x346E, 0x0004) => ("Moza Racing", "MOZA R5 Wheel Base", DeviceCategory::RacingWheel),
        (0x346E, 0x0005) => ("Moza Racing", "MOZA R3 Wheel Base", DeviceCategory::RacingWheel),
        (0x346E, 0x0006) => ("Moza Racing", "MOZA R12 Wheel Base", DeviceCategory::RacingWheel),
        (0x346E, 0x0001) => ("Moza Racing", "MOZA R16/R21 Wheel Base", DeviceCategory::RacingWheel),
        (0x346E, 0x0003) => ("Moza Racing", "MOZA CRP/SRP Pedals", DeviceCategory::RudderPedals),
        (0x30B7, 0x1001) => ("Heusinkveld", "Heusinkveld Sim Pedals Sprint", DeviceCategory::RudderPedals),
        (0x30B7, 0x1002) => ("Heusinkveld", "Heusinkveld Sim Pedals Ultimate+", DeviceCategory::RudderPedals),
        (0x2433, 0xF300) | (0x2433, 0xF301) => ("Asetek SimSports", "Asetek Direct Drive Wheel Base", DeviceCategory::RacingWheel),

        // --- Logitech / Logitech G (0x046D) ---
        (0x046D, 0xC54D) | (0x046D, 0xC09B) => ("Logitech G", "Logitech G Pro X Superlight 2", DeviceCategory::Mouse),
        (0x046D, 0xC547) | (0x046D, 0xC094) => ("Logitech G", "Logitech G Pro X Superlight", DeviceCategory::Mouse),
        (0x046D, 0xC08B) => ("Logitech G", "Logitech G502 Hero", DeviceCategory::Mouse),
        (0x046D, 0xC099) => ("Logitech G", "Logitech G502 X Plus", DeviceCategory::Mouse),
        (0x046D, 0xC53F) => ("Logitech G", "Logitech G305 Lightspeed", DeviceCategory::Mouse),
        (0x046D, 0xC541) => ("Logitech G", "Logitech G915 Lightspeed", DeviceCategory::Keyboard),
        (0x046D, 0xC24F) => ("Logitech G", "Logitech G29 Driving Force", DeviceCategory::RacingWheel),
        (0x046D, 0xC262) => ("Logitech G", "Logitech G920 Driving Force", DeviceCategory::RacingWheel),
        (0x046D, 0xC266) => ("Logitech G", "Logitech G923 Racing Wheel", DeviceCategory::RacingWheel),
        (0x046D, 0xC215) => ("Logitech", "Logitech Extreme 3D Pro", DeviceCategory::FlightStick),
        (0x046D, 0x2221) => ("Logitech G", "X56 Rhino Stick", DeviceCategory::FlightStick),
        (0x046D, 0xA221) => ("Logitech G", "X56 Rhino Throttle", DeviceCategory::Throttle),
        (0x046D, 0x405F) => ("Logitech", "Logitech Wireless Device (Unifying)", DeviceCategory::GenericHid),
        (0x046D, 0x4079) => ("Logitech", "Logitech Wireless Receiver", DeviceCategory::GenericHid),

        // --- Razer (0x1532) ---
        (0x1532, 0x00C0) | (0x1532, 0x00C1) => ("Razer", "Razer Viper V3 Pro", DeviceCategory::Mouse),
        (0x1532, 0x00B6) | (0x1532, 0x00B7) => ("Razer", "Razer DeathAdder V3 Pro", DeviceCategory::Mouse),
        (0x1532, 0x0099) => ("Razer", "Razer Basilisk V3", DeviceCategory::Mouse),
        (0x1532, 0x02A6) => ("Razer", "Razer Huntsman V3 Pro", DeviceCategory::Keyboard),
        (0x1532, 0x0A29) => ("Razer", "Razer Wolverine V2 Chroma", DeviceCategory::Gamepad),

        // --- Wooting (0x31E3) ---
        (0x31E3, 0x1310) | (0x31E3, 0x1312) => ("Wooting", "Wooting 60HE", DeviceCategory::Keyboard),
        (0x31E3, 0x1320) | (0x31E3, 0x1322) => ("Wooting", "Wooting 60HE+", DeviceCategory::Keyboard),
        (0x31E3, 0x1400) | (0x31E3, 0x1402) => ("Wooting", "Wooting 80HE", DeviceCategory::Keyboard),
        (0x31E3, 0x1220) => ("Wooting", "Wooting Two HE", DeviceCategory::Keyboard),

        // --- Microsoft Xbox (0x045E) ---
        (0x045E, 0x028E) => ("Microsoft", "Xbox 360 Controller", DeviceCategory::Gamepad),
        (0x045E, 0x02FF) | (0x045E, 0x02EA) => ("Microsoft", "Xbox One Wireless Controller", DeviceCategory::Gamepad),
        (0x045E, 0x0B12) | (0x045E, 0x0B13) => ("Microsoft", "Xbox Wireless Controller (Series X|S)", DeviceCategory::Gamepad),
        (0x045E, 0x0B00) | (0x045E, 0x0B05) => ("Microsoft", "Xbox Elite Wireless Controller Series 2", DeviceCategory::Gamepad),

        // --- Sony PlayStation (0x054C) ---
        (0x054C, 0x05C4) | (0x054C, 0x09CC) => ("Sony", "DualShock 4 Wireless Controller", DeviceCategory::Gamepad),
        (0x054C, 0x0CE6) => ("Sony", "DualSense Wireless Controller", DeviceCategory::Gamepad),
        (0x054C, 0x0DF2) => ("Sony", "DualSense Edge Wireless Controller", DeviceCategory::Gamepad),

        // --- Nintendo (0x057E) & 8BitDo (0x2DC8) ---
        (0x057E, 0x2009) => ("Nintendo", "Nintendo Switch Pro Controller", DeviceCategory::Gamepad),
        (0x2DC8, 0x3106) | (0x2DC8, 0x310A) => ("8BitDo", "8BitDo Ultimate Wireless Controller", DeviceCategory::Gamepad),
        (0x2DC8, 0x6001) => ("8BitDo", "8BitDo Pro 2 Controller", DeviceCategory::Gamepad),

        _ => return None,
    };

    Some(KnownProduct {
        manufacturer: entry.0,
        product: entry.1,
        category: entry.2,
    })
}

/// Vendor-only lookup for fallback naming when an exact PID isn't listed yet.
pub fn lookup_vendor(vid: u16) -> Option<&'static str> {
    let vendor = match vid {
        0x231D => "VKBsim",
        0x3344 => "Virpil Controls",
        0x4098 => "WinWing",
        0x044F => "Thrustmaster",
        0x16D0 => "MFG",
        0x068E => "CH Products",
        0x06A3 => "Saitek",
        0x294B => "Honeycomb",
        0x10F5 => "Turtle Beach",
        0x0FD9 => "Elgato",
        0x0EB7 => "Fanatec",
        0x346E => "Moza Racing",
        0x30B7 => "Heusinkveld",
        0x3670 => "Simagic",
        0x2433 => "Asetek SimSports",
        0x046D => "Logitech",
        0x1532 => "Razer",
        0x1B1C => "Corsair",
        0x1038 => "SteelSeries",
        0x31E3 => "Wooting",
        0x3710 => "Pulsar",
        0x3367 => "Endgame Gear",
        0x361D => "Finalmouse",
        0x3434 => "Keychron",
        0x045E => "Microsoft",
        0x054C => "Sony",
        0x057E => "Nintendo",
        0x2DC8 => "8BitDo",
        0x0B05 => "ASUS ROG",
        0x258A => "Sino Wealth",
        0x04D9 => "Holtek",
        0x1D50 => "OpenMoko",
        0x2341 => "Arduino",
        0x16C0 => "Van Ooijen / Teensy",
        0x1462 => "MSI",
        0x0DB0 => "MSI Audio",
        _ => return None,
    };
    Some(vendor)
}
