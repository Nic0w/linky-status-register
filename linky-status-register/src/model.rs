/// State of a contact (Open or Closed).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ContactState {
    /// Contact is closed.
    Closed,
    /// Contact is open.
    Open,
}

/// Status of the breaking device (relay).
/// Bits 1-3.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BreakingDeviceStatus {
    /// Device is closed.
    Closed,
    /// Open due to over-power.
    OpenOverPower,
    /// Open due to over-voltage.
    OpenOverVoltage,
    /// Open due to load shedding.
    OpenLoadShedding,
    /// Open on PLC or Euridis command.
    OpenCommand,
    /// Open due to over-heating with current > max switching current.
    OpenOverHeatingCritical,
    /// Open due to over-heating with current < max switching current.
    OpenOverHeating,
}

/// Operation mode of the meter (Consumer or Producer).
/// Bit 8.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum OperationMode {
    /// Consumer mode.
    Consumer,
    /// Producer mode.
    Producer,
}

/// Direction of active energy.
/// Bit 9.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum EnergyDirection {
    /// Positive active energy.
    Positive,
    /// Negative active energy.
    Negative,
}

/// Current Tariff index on Supply Contract.
/// Bits 10-13.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TariffIndex {
    /// Energy allocated to Index 1.
    Index1,
    /// Energy allocated to Index 2.
    Index2,
    /// Energy allocated to Index 3.
    Index3,
    /// Energy allocated to Index 4.
    Index4,
    /// Energy allocated to Index 5.
    Index5,
    /// Energy allocated to Index 6.
    Index6,
    /// Energy allocated to Index 7.
    Index7,
    /// Energy allocated to Index 8.
    Index8,
    /// Energy allocated to Index 9.
    Index9,
    /// Energy allocated to Index 10.
    Index10,
    /// Unknown/Reserved index (for values > 9).
    Unknown,
}

/// Current Tariff index on Distributor Contract.
/// Bits 14-15.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum DistributorTariffIndex {
    /// Energy allocated to Index 1.
    Index1,
    /// Energy allocated to Index 2.
    Index2,
    /// Energy allocated to Index 3.
    Index3,
    /// Energy allocated to Index 4.
    Index4,
}

/// Tele-information Output State.
/// Bit 17.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TeleInfoMode {
    /// Historic mode.
    Historic,
    /// Standard mode.
    Standard,
}

/// Euridis Communication Output State.
/// Bits 19-20.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum EuridisState {
    /// Disabled.
    Disabled,
    /// Enabled without security.
    EnabledNoSecurity,
    /// Enabled with security.
    EnabledSecurity,
    /// Unknown state.
    Unknown,
}

/// CPL (PLC) Status.
/// Bits 21-22.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PlcStatus {
    /// New/Unlock.
    NewUnlock,
    /// New/Lock.
    NewLock,
    /// Registered.
    Registered,
    /// Unknown status.
    Unknown,
}

/// Tempo Contract Color.
/// Bits 24-25 and 26-27.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum TempoColor {
    /// No announcement.
    NoAnnouncement,
    /// Blue.
    Blue,
    /// White.
    White,
    /// Red.
    Red,
}

/// Mobile Peak (PM) Status or Notice.
/// Bits 28-29 (Notice) and 30-31 (Status).
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MobilePeak {
    /// No notice or peak in progress.
    None,
    /// PM 1 notice or in progress.
    PM1,
    /// PM 2 notice or in progress.
    PM2,
    /// PM 3 notice or in progress.
    PM3,
}

/// Represents the decoded status register of the Linky meter.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct LinkyStatus {
    /// Dry Contact state (Bit 0).
    /// 0 = Closed, 1 = Open.
    pub dry_contact: ContactState,

    /// Breaking Device state (Bits 1-3).
    /// Indicates if the breaking device is closed or open (and why).
    pub breaking_device: BreakingDeviceStatus,

    /// Distributor Terminal Cover state (Bit 4).
    /// 0 = Closed, 1 = Open.
    pub terminal_cover: ContactState,

    /// Over-voltage on a Phase (Bit 6).
    /// true if over-voltage is detected.
    pub over_voltage: bool,

    /// Reference Power Exceeded (Bit 7).
    /// true if excess is in progress.
    pub power_exceeded: bool,

    /// Producer/Consumer Operation (Bit 8).
    pub operation_mode: OperationMode,

    /// Active Energy Direction (Bit 9).
    pub energy_direction: EnergyDirection,

    /// Current Tariff on Supply Contract (Bits 10-13).
    /// Indices 1 to 10.
    pub supply_tariff: TariffIndex,

    /// Current Tariff on Distributor Contract (Bits 14-15).
    /// Indices 1 to 4.
    pub distributor_tariff: DistributorTariffIndex,

    /// Clock Degraded Mode (Bit 16).
    /// true if clock is in degraded mode (loss of internal clock timestamp).
    pub clock_degraded: bool,

    /// Tele-information Output State (Bit 17).
    pub tele_info_mode: TeleInfoMode,

    /// Euridis Communication Output State (Bits 19-20).
    pub euridis_state: EuridisState,

    /// PLC Status (Bits 21-22).
    pub plc_status: PlcStatus,

    /// PLC Synchronization (Bit 23).
    /// true if meter is synchronized.
    pub plc_synchronized: bool,

    /// Day Color for Historic Tempo Contract (Bits 24-25).
    pub tempo_day_color: TempoColor,

    /// Tomorrow's Color for Historic Tempo Contract (Bits 26-27).
    pub tempo_tomorrow_color: TempoColor,

    /// Mobile Peak Notice (Bits 28-29).
    pub mobile_peak_notice: MobilePeak,

    /// Mobile Peak Status (Bits 30-31).
    pub mobile_peak_status: MobilePeak,
}

impl From<u32> for LinkyStatus {
    fn from(value: u32) -> Self {
        Self {
            dry_contact: ContactState::from_bit(value, 0),
            breaking_device: BreakingDeviceStatus::from(((value >> 1) & 0x7) as u8),
            terminal_cover: ContactState::from_bit(value, 4),
            // Bit 5 Unused
            over_voltage: ((value >> 6) & 1) == 1,
            power_exceeded: ((value >> 7) & 1) == 1,
            operation_mode: match (value >> 8) & 1 {
                0 => OperationMode::Consumer,
                _ => OperationMode::Producer,
            },
            energy_direction: match (value >> 9) & 1 {
                0 => EnergyDirection::Positive,
                _ => EnergyDirection::Negative,
            },
            supply_tariff: TariffIndex::from(((value >> 10) & 0xF) as u8),
            distributor_tariff: DistributorTariffIndex::from(((value >> 14) & 0x3) as u8),
            clock_degraded: ((value >> 16) & 1) == 1,
            tele_info_mode: match (value >> 17) & 1 {
                0 => TeleInfoMode::Historic,
                _ => TeleInfoMode::Standard,
            },
            // Bit 18 Unused
            euridis_state: EuridisState::from(((value >> 19) & 0x3) as u8),
            plc_status: PlcStatus::from(((value >> 21) & 0x3) as u8),
            plc_synchronized: ((value >> 23) & 1) == 1,
            tempo_day_color: TempoColor::from(((value >> 24) & 0x3) as u8),
            tempo_tomorrow_color: TempoColor::from(((value >> 26) & 0x3) as u8),
            mobile_peak_notice: MobilePeak::from(((value >> 28) & 0x3) as u8),
            mobile_peak_status: MobilePeak::from(((value >> 30) & 0x3) as u8),
        }
    }
}

impl std::str::FromStr for LinkyStatus {
    type Err = crate::errors::StatusRegisterError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let value = crate::parsing::parse_hex(s)?;
        Ok(LinkyStatus::from(value))
    }
}

impl ContactState {
    fn from_bit(value: u32, bit_position: u8) -> Self {
        match (value >> bit_position) & 1 {
            0 => ContactState::Closed,
            _ => ContactState::Open,
        }
    }
}

impl From<u8> for BreakingDeviceStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => BreakingDeviceStatus::Closed,
            1 => BreakingDeviceStatus::OpenOverPower,
            2 => BreakingDeviceStatus::OpenOverVoltage,
            3 => BreakingDeviceStatus::OpenLoadShedding,
            4 => BreakingDeviceStatus::OpenCommand,
            5 => BreakingDeviceStatus::OpenOverHeatingCritical,
            6 => BreakingDeviceStatus::OpenOverHeating,
            _ => BreakingDeviceStatus::Closed, // Default/Fallback
        }
    }
}

impl From<u8> for TariffIndex {
    fn from(value: u8) -> Self {
        match value {
            0 => TariffIndex::Index1,
            1 => TariffIndex::Index2,
            2 => TariffIndex::Index3,
            3 => TariffIndex::Index4,
            4 => TariffIndex::Index5,
            5 => TariffIndex::Index6,
            6 => TariffIndex::Index7,
            7 => TariffIndex::Index8,
            8 => TariffIndex::Index9,
            9 => TariffIndex::Index10,
            _ => TariffIndex::Unknown,
        }
    }
}

impl From<u8> for DistributorTariffIndex {
    fn from(value: u8) -> Self {
        match value {
            0 => DistributorTariffIndex::Index1,
            1 => DistributorTariffIndex::Index2,
            2 => DistributorTariffIndex::Index3,
            3 => DistributorTariffIndex::Index4,
            _ => DistributorTariffIndex::Index1, // Default to 1
        }
    }
}

impl From<u8> for EuridisState {
    fn from(value: u8) -> Self {
        match value {
            0 => EuridisState::Disabled,
            1 => EuridisState::EnabledNoSecurity,
            3 => EuridisState::EnabledSecurity,
            _ => EuridisState::Unknown,
        }
    }
}

impl From<u8> for PlcStatus {
    fn from(value: u8) -> Self {
        match value {
            0 => PlcStatus::NewUnlock,
            1 => PlcStatus::NewLock,
            2 => PlcStatus::Registered,
            _ => PlcStatus::Unknown,
        }
    }
}

impl From<u8> for TempoColor {
    fn from(value: u8) -> Self {
        match value {
            1 => TempoColor::Blue,
            2 => TempoColor::White,
            3 => TempoColor::Red,
            _ => TempoColor::NoAnnouncement,
        }
    }
}

impl From<u8> for MobilePeak {
    fn from(value: u8) -> Self {
        match value {
            1 => MobilePeak::PM1,
            2 => MobilePeak::PM2,
            3 => MobilePeak::PM3,
            _ => MobilePeak::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dry_contact() {
        // Bit 0: 0 = Closed
        let status = LinkyStatus::from(0);
        assert_eq!(status.dry_contact, ContactState::Closed);

        // Bit 0: 1 = Open
        let status = LinkyStatus::from(1);
        assert_eq!(status.dry_contact, ContactState::Open);
    }

    #[test]
    fn test_breaking_device() {
        // Bits 1-3
        // 0 = Closed
        assert_eq!(
            LinkyStatus::from(0).breaking_device,
            BreakingDeviceStatus::Closed
        );
        // 1 = 001 (shifted 1) = 2 in u32
        assert_eq!(
            LinkyStatus::from(1 << 1).breaking_device,
            BreakingDeviceStatus::OpenOverPower
        );
        // 2 = 010 (shifted 1) = 4 in u32
        assert_eq!(
            LinkyStatus::from(2 << 1).breaking_device,
            BreakingDeviceStatus::OpenOverVoltage
        );
        // ...
        assert_eq!(
            LinkyStatus::from(3 << 1).breaking_device,
            BreakingDeviceStatus::OpenLoadShedding
        );
        assert_eq!(
            LinkyStatus::from(4 << 1).breaking_device,
            BreakingDeviceStatus::OpenCommand
        );
        assert_eq!(
            LinkyStatus::from(5 << 1).breaking_device,
            BreakingDeviceStatus::OpenOverHeatingCritical
        );
        assert_eq!(
            LinkyStatus::from(6 << 1).breaking_device,
            BreakingDeviceStatus::OpenOverHeating
        );
    }

    #[test]
    fn test_terminal_cover() {
        // Bit 4
        assert_eq!(LinkyStatus::from(0).terminal_cover, ContactState::Closed);
        assert_eq!(LinkyStatus::from(1 << 4).terminal_cover, ContactState::Open);
    }

    #[test]
    fn test_over_voltage() {
        // Bit 6
        assert!(!LinkyStatus::from(0).over_voltage);
        assert!(LinkyStatus::from(1 << 6).over_voltage);
    }

    #[test]
    fn test_power_exceeded() {
        // Bit 7
        assert!(!LinkyStatus::from(0).power_exceeded);
        assert!(LinkyStatus::from(1 << 7).power_exceeded);
    }

    #[test]
    fn test_operation_mode() {
        // Bit 8
        assert_eq!(LinkyStatus::from(0).operation_mode, OperationMode::Consumer);
        assert_eq!(
            LinkyStatus::from(1 << 8).operation_mode,
            OperationMode::Producer
        );
    }

    #[test]
    fn test_energy_direction() {
        // Bit 9
        assert_eq!(
            LinkyStatus::from(0).energy_direction,
            EnergyDirection::Positive
        );
        assert_eq!(
            LinkyStatus::from(1 << 9).energy_direction,
            EnergyDirection::Negative
        );
    }

    #[test]
    fn test_supply_tariff() {
        // Bits 10-13
        assert_eq!(LinkyStatus::from(0).supply_tariff, TariffIndex::Index1);
        assert_eq!(
            LinkyStatus::from(1 << 10).supply_tariff,
            TariffIndex::Index2
        );
        assert_eq!(
            LinkyStatus::from(9 << 10).supply_tariff,
            TariffIndex::Index10
        );
        // 15 = Unknown
        assert_eq!(
            LinkyStatus::from(15 << 10).supply_tariff,
            TariffIndex::Unknown
        );
    }

    #[test]
    fn test_distributor_tariff() {
        // Bits 14-15
        assert_eq!(
            LinkyStatus::from(0).distributor_tariff,
            DistributorTariffIndex::Index1
        );
        assert_eq!(
            LinkyStatus::from(1 << 14).distributor_tariff,
            DistributorTariffIndex::Index2
        );
        assert_eq!(
            LinkyStatus::from(2 << 14).distributor_tariff,
            DistributorTariffIndex::Index3
        );
        assert_eq!(
            LinkyStatus::from(3 << 14).distributor_tariff,
            DistributorTariffIndex::Index4
        );
    }

    #[test]
    fn test_clock_degraded() {
        // Bit 16
        assert!(!LinkyStatus::from(0).clock_degraded);
        assert!(LinkyStatus::from(1 << 16).clock_degraded);
    }

    #[test]
    fn test_tele_info_mode() {
        // Bit 17
        assert_eq!(LinkyStatus::from(0).tele_info_mode, TeleInfoMode::Historic);
        assert_eq!(
            LinkyStatus::from(1 << 17).tele_info_mode,
            TeleInfoMode::Standard
        );
    }

    #[test]
    fn test_euridis_state() {
        // Bits 19-20
        assert_eq!(LinkyStatus::from(0).euridis_state, EuridisState::Disabled);
        assert_eq!(
            LinkyStatus::from(1 << 19).euridis_state,
            EuridisState::EnabledNoSecurity
        );
        // 2 = binary 10 (not used in spec? spec says 11=EnabledSecurity)
        // Spec says: 00=Disabled, 01=EnabledNoSec, 11=EnabledSec
        // 11 binary is 3 decimal.
        assert_eq!(
            LinkyStatus::from(3 << 19).euridis_state,
            EuridisState::EnabledSecurity
        );
        // 2 is unknown ?
        assert_eq!(
            LinkyStatus::from(2 << 19).euridis_state,
            EuridisState::Unknown
        );
    }

    #[test]
    fn test_plc_status() {
        // Bits 21-22
        // 00=New/Unlock, 01=New/Lock, 10=Registered
        assert_eq!(LinkyStatus::from(0).plc_status, PlcStatus::NewUnlock);
        assert_eq!(LinkyStatus::from(1 << 21).plc_status, PlcStatus::NewLock);
        assert_eq!(LinkyStatus::from(2 << 21).plc_status, PlcStatus::Registered);
        assert_eq!(LinkyStatus::from(3 << 21).plc_status, PlcStatus::Unknown);
    }

    #[test]
    fn test_plc_synchronized() {
        // Bit 23
        assert!(!LinkyStatus::from(0).plc_synchronized);
        assert!(LinkyStatus::from(1 << 23).plc_synchronized);
    }

    #[test]
    fn test_tempo_day_color() {
        // Bits 24-25
        assert_eq!(
            LinkyStatus::from(0).tempo_day_color,
            TempoColor::NoAnnouncement
        );
        assert_eq!(LinkyStatus::from(1 << 24).tempo_day_color, TempoColor::Blue);
        assert_eq!(
            LinkyStatus::from(2 << 24).tempo_day_color,
            TempoColor::White
        );
        assert_eq!(LinkyStatus::from(3 << 24).tempo_day_color, TempoColor::Red);
    }

    #[test]
    fn test_tempo_tomorrow_color() {
        // Bits 26-27
        assert_eq!(
            LinkyStatus::from(0).tempo_tomorrow_color,
            TempoColor::NoAnnouncement
        );
        assert_eq!(
            LinkyStatus::from(1 << 26).tempo_tomorrow_color,
            TempoColor::Blue
        );
        assert_eq!(
            LinkyStatus::from(2 << 26).tempo_tomorrow_color,
            TempoColor::White
        );
        assert_eq!(
            LinkyStatus::from(3 << 26).tempo_tomorrow_color,
            TempoColor::Red
        );
    }

    #[test]
    fn test_mobile_peak_notice() {
        // Bits 28-29
        assert_eq!(LinkyStatus::from(0).mobile_peak_notice, MobilePeak::None);
        assert_eq!(
            LinkyStatus::from(1 << 28).mobile_peak_notice,
            MobilePeak::PM1
        );
        assert_eq!(
            LinkyStatus::from(2 << 28).mobile_peak_notice,
            MobilePeak::PM2
        );
        assert_eq!(
            LinkyStatus::from(3 << 28).mobile_peak_notice,
            MobilePeak::PM3
        );
    }

    #[test]
    fn test_mobile_peak_status() {
        // Bits 30-31
        assert_eq!(LinkyStatus::from(0).mobile_peak_status, MobilePeak::None);
        assert_eq!(
            LinkyStatus::from(1 << 30).mobile_peak_status,
            MobilePeak::PM1
        );
        assert_eq!(
            LinkyStatus::from(2 << 30).mobile_peak_status,
            MobilePeak::PM2
        );
        assert_eq!(
            LinkyStatus::from(3 << 30).mobile_peak_status,
            MobilePeak::PM3
        );
    }

    #[test]
    fn test_from_str() {
        use std::str::FromStr;
        let s = "00000001";
        let status = LinkyStatus::from_str(s).unwrap();
        assert_eq!(status.dry_contact, ContactState::Open);

        let invalid = "GV";
        assert!(LinkyStatus::from_str(invalid).is_err());
    }
}
