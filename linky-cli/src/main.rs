use clap::Parser;
use colored::Colorize;
use linky_status_register::model::{
    BreakingDeviceStatus, ContactState, DistributorTariffIndex, EnergyDirection, EuridisState,
    LinkyStatus, MobilePeak, OperationMode, PlcStatus, TariffIndex, TeleInfoMode, TempoColor,
};
use std::str::FromStr;

#[derive(Parser, Debug)]
#[command(version, about = "Linky Status Register CLI", long_about = None)]
struct Args {
    /// First status register (Hexadecimal)
    #[arg(index = 1)]
    status1: String,

    /// Second status register (Hexadecimal) - for comparison
    #[arg(index = 2)]
    status2: Option<String>,
}

fn main() {
    let args = Args::parse();

    match args.status2 {
        Some(s2) => compare_statuses(&args.status1, &s2),
        None => describe_status(&args.status1),
    }
}

fn describe_status(hex: &str) {
    let status = match LinkyStatus::from_str(hex) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{} {}", "Erreur:".red().bold(), e);
            std::process::exit(1);
        }
    };

    println!(
        "{}",
        "Description du registre d'état Linky".bold().underline()
    );
    print_field("Contact Sec", &format_contact(status.dry_contact));
    print_field(
        "Organe de coupure",
        &format_breaking_device(status.breaking_device),
    );
    print_field(
        "Cache Borne Distributeur",
        &format_contact(status.terminal_cover),
    );
    print_field("Surtension", &format_bool(status.over_voltage));
    print_field("Dépassement Puissance", &format_bool(status.power_exceeded));
    print_field(
        "Mode de Fonctionnement",
        &format_operation_mode(status.operation_mode),
    );
    print_field(
        "Sens Energie Active",
        &format_energy_direction(status.energy_direction),
    );
    print_field("Tarif Fournisseur", &format_tariff(status.supply_tariff));
    print_field(
        "Tarif Distributeur",
        &format_distributor_tariff(status.distributor_tariff),
    );
    print_field("Horloge Dégradée", &format_bool(status.clock_degraded));
    print_field("Mode Télé-info", &format_tele_info(status.tele_info_mode));
    print_field("État Euridis", &format_euridis(status.euridis_state));
    print_field("État CPL", &format_plc(status.plc_status));
    print_field("Synchro CPL", &format_bool(status.plc_synchronized));
    print_field(
        "Couleur Tempo (Jour)",
        &format_tempo(status.tempo_day_color),
    );
    print_field(
        "Couleur Tempo (Demain)",
        &format_tempo(status.tempo_tomorrow_color),
    );
    print_field(
        "Préavis Pointe Mobile",
        &format_mobile_peak(status.mobile_peak_notice),
    );
    print_field(
        "Pointe Mobile",
        &format_mobile_peak(status.mobile_peak_status),
    );
}

fn compare_statuses(hex1: &str, hex2: &str) {
    let s1 = LinkyStatus::from_str(hex1).unwrap_or_else(|e| {
        eprintln!("{} Status 1 invalid: {}", "Erreur:".red().bold(), e);
        std::process::exit(1);
    });
    let s2 = LinkyStatus::from_str(hex2).unwrap_or_else(|e| {
        eprintln!("{} Status 2 invalid: {}", "Erreur:".red().bold(), e);
        std::process::exit(1);
    });

    println!(
        "{}",
        format!("Comparaison: {} -> {}", hex1, hex2)
            .bold()
            .underline()
    );

    compare_field(
        "Contact Sec",
        &format_contact(s1.dry_contact),
        &format_contact(s2.dry_contact),
    );
    compare_field(
        "Organe de coupure",
        &format_breaking_device(s1.breaking_device),
        &format_breaking_device(s2.breaking_device),
    );
    compare_field(
        "Cache Borne Distributeur",
        &format_contact(s1.terminal_cover),
        &format_contact(s2.terminal_cover),
    );
    compare_field(
        "Surtension",
        &format_bool(s1.over_voltage),
        &format_bool(s2.over_voltage),
    );
    compare_field(
        "Dépassement Puissance",
        &format_bool(s1.power_exceeded),
        &format_bool(s2.power_exceeded),
    );
    compare_field(
        "Mode de Fonctionnement",
        &format_operation_mode(s1.operation_mode),
        &format_operation_mode(s2.operation_mode),
    );
    compare_field(
        "Sens Energie Active",
        &format_energy_direction(s1.energy_direction),
        &format_energy_direction(s2.energy_direction),
    );
    compare_field(
        "Tarif Fournisseur",
        &format_tariff(s1.supply_tariff),
        &format_tariff(s2.supply_tariff),
    );
    compare_field(
        "Tarif Distributeur",
        &format_distributor_tariff(s1.distributor_tariff),
        &format_distributor_tariff(s2.distributor_tariff),
    );
    compare_field(
        "Horloge Dégradée",
        &format_bool(s1.clock_degraded),
        &format_bool(s2.clock_degraded),
    );
    compare_field(
        "Mode Télé-info",
        &format_tele_info(s1.tele_info_mode),
        &format_tele_info(s2.tele_info_mode),
    );
    compare_field(
        "État Euridis",
        &format_euridis(s1.euridis_state),
        &format_euridis(s2.euridis_state),
    );
    compare_field(
        "État CPL",
        &format_plc(s1.plc_status),
        &format_plc(s2.plc_status),
    );
    compare_field(
        "Synchro CPL",
        &format_bool(s1.plc_synchronized),
        &format_bool(s2.plc_synchronized),
    );
    compare_field(
        "Couleur Tempo (Jour)",
        &format_tempo(s1.tempo_day_color),
        &format_tempo(s2.tempo_day_color),
    );
    compare_field(
        "Couleur Tempo (Demain)",
        &format_tempo(s1.tempo_tomorrow_color),
        &format_tempo(s2.tempo_tomorrow_color),
    );
    compare_field(
        "Préavis Pointe Mobile",
        &format_mobile_peak(s1.mobile_peak_notice),
        &format_mobile_peak(s2.mobile_peak_notice),
    );
    compare_field(
        "Pointe Mobile",
        &format_mobile_peak(s1.mobile_peak_status),
        &format_mobile_peak(s2.mobile_peak_status),
    );
}

fn print_field(label: &str, value: &str) {
    println!("{:<30}: {}", label, value);
}

fn compare_field(label: &str, v1: &str, v2: &str) {
    if v1 != v2 {
        println!("{:<30}: {} -> {}", label, v1.red(), v2.green());
    }
}

// Formatters

fn format_bool(val: bool) -> String {
    if val {
        "Oui".to_string()
    } else {
        "Non".to_string()
    }
}

fn format_contact(val: ContactState) -> String {
    match val {
        ContactState::Closed => "Fermé".to_string(),
        ContactState::Open => "Ouvert".to_string(),
    }
}

fn format_breaking_device(val: BreakingDeviceStatus) -> String {
    match val {
        BreakingDeviceStatus::Closed => "Fermé".to_string(),
        BreakingDeviceStatus::OpenOverPower => "Ouvert (Surbuissance)".to_string(),
        BreakingDeviceStatus::OpenOverVoltage => "Ouvert (Surtension)".to_string(),
        BreakingDeviceStatus::OpenLoadShedding => "Ouvert (Délestage)".to_string(),
        BreakingDeviceStatus::OpenCommand => "Ouvert (Commande CPL/Euridis)".to_string(),
        BreakingDeviceStatus::OpenOverHeatingCritical => "Ouvert (Surchauffe Critique)".to_string(),
        BreakingDeviceStatus::OpenOverHeating => "Ouvert (Surchauffe)".to_string(),
    }
}

fn format_operation_mode(val: OperationMode) -> String {
    match val {
        OperationMode::Consumer => "Consommateur".to_string(),
        OperationMode::Producer => "Producteur".to_string(),
    }
}

fn format_energy_direction(val: EnergyDirection) -> String {
    match val {
        EnergyDirection::Positive => "Positive".to_string(),
        EnergyDirection::Negative => "Négative".to_string(),
    }
}

fn format_tariff(val: TariffIndex) -> String {
    match val {
        TariffIndex::Index1 => "Index 1".to_string(),
        TariffIndex::Index2 => "Index 2".to_string(),
        TariffIndex::Index3 => "Index 3".to_string(),
        TariffIndex::Index4 => "Index 4".to_string(),
        TariffIndex::Index5 => "Index 5".to_string(),
        TariffIndex::Index6 => "Index 6".to_string(),
        TariffIndex::Index7 => "Index 7".to_string(),
        TariffIndex::Index8 => "Index 8".to_string(),
        TariffIndex::Index9 => "Index 9".to_string(),
        TariffIndex::Index10 => "Index 10".to_string(),
        TariffIndex::Unknown => "Inconnu".to_string(),
    }
}

fn format_distributor_tariff(val: DistributorTariffIndex) -> String {
    match val {
        DistributorTariffIndex::Index1 => "Index 1".to_string(),
        DistributorTariffIndex::Index2 => "Index 2".to_string(),
        DistributorTariffIndex::Index3 => "Index 3".to_string(),
        DistributorTariffIndex::Index4 => "Index 4".to_string(),
    }
}

fn format_tele_info(val: TeleInfoMode) -> String {
    match val {
        TeleInfoMode::Historic => "Historique".to_string(),
        TeleInfoMode::Standard => "Standard".to_string(),
    }
}

fn format_euridis(val: EuridisState) -> String {
    match val {
        EuridisState::Disabled => "Désactivé".to_string(),
        EuridisState::EnabledNoSecurity => "Activé (Sans Sécurité)".to_string(),
        EuridisState::EnabledSecurity => "Activé (Sécurisé)".to_string(),
        EuridisState::Unknown => "Inconnu".to_string(),
    }
}

fn format_plc(val: PlcStatus) -> String {
    match val {
        PlcStatus::NewUnlock => "Nouveau/Déverrouillé".to_string(),
        PlcStatus::NewLock => "Nouveau/Verrouillé".to_string(),
        PlcStatus::Registered => "Enregistré".to_string(),
        PlcStatus::Unknown => "Inconnu".to_string(),
    }
}

fn format_tempo(val: TempoColor) -> String {
    match val {
        TempoColor::NoAnnouncement => "Pas d'annonce".to_string(),
        TempoColor::Blue => "Bleu".blue().to_string(),
        TempoColor::White => "Blanc".to_string(), // White might be invisible on light theme, keep default color
        TempoColor::Red => "Rouge".red().to_string(),
    }
}

fn format_mobile_peak(val: MobilePeak) -> String {
    match val {
        MobilePeak::None => "Aucun".to_string(),
        MobilePeak::PM1 => "PM1".to_string(),
        MobilePeak::PM2 => "PM2".to_string(),
        MobilePeak::PM3 => "PM3".to_string(),
    }
}
