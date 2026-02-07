def parse_linky_status_register(hex_string: str) -> dict:
    """
    Analyse un registre de statuts de 8 caractères hexadécimaux provenant
    d'un compteur Linky en mode standard.

    Args:
        hex_string: Une chaîne de 8 caractères représentant le registre en hexadécimal.

    Returns:
        Un dictionnaire contenant l'état décodé de chaque fonction du registre.
        
    Raises:
        ValueError: Si l'entrée n'est pas une chaîne hexadécimale de 8 caractères valide.
    """
    # --- Validation de l'entrée ---
    if not isinstance(hex_string, str) or len(hex_string) != 8:
        raise ValueError("L'entrée doit être une chaîne de 8 caractères.")
    try:
        # Conversion de la chaîne hexadécimale en un entier pour les opérations binaires
        register_int = int(hex_string, 16)
    except ValueError:
        raise ValueError("L'entrée doit être une chaîne hexadécimale valide.")

    # --- Dictionnaires de mappage (basés sur le document, pages 24-25) ---
    # [cite_start]Source: [cite: 597, 604]
    
    # Mappages pour les champs sur plusieurs bits
    organe_coupure_map = {
        0: "fermé",
        1: "ouvert sur surpuissance",
        2: "ouvert sur surtension",
        3: "ouvert sur délestage",
        4: "ouvert sur ordre CPL ou Euridis",
        5: "ouvert sur une surchauffe (courant > I commutation max)",
        6: "ouvert sur une surchauffe (courant < I commutation max)"
    }
    euridis_map = {
        0: "désactivée",
        1: "activée sans sécurité",
        3: "activée avec sécurité"
    }
    cpl_status_map = {0: "New/Unlock", 1: "New/Lock", 2: "Registered"}
    tempo_color_map = {0: "Pas d'annonce", 1: "Bleu", 2: "Blanc", 3: "Rouge"}
    preavis_pm_map = {
        0: "pas de préavis en cours",
        1: "préavis PM1 en cours",
        2: "préavis PM2 en cours",
        3: "préavis PM3 en cours"
    }
    pointe_mobile_map = {
        0: "Pas de pointe mobile",
        1: "PM1 en cours",
        2: "PM2 en cours",
        3: "PM3 en cours"
    }

    # --- Extraction et interprétation des bits ---
    
    def get_bits(value, start_bit, num_bits=1):
        """Fonction utilitaire pour extraire un ou plusieurs bits."""
        mask = (1 << num_bits) - 1
        return (value >> start_bit) & mask

    # Dictionnaire pour stocker les résultats
    status = {}

    # [cite_start]Bit 0: Contact sec [cite: 597]
    status["Contact sec"] = "ouvert" if get_bits(register_int, 0) == 1 else "fermé"

    # [cite_start]Bits 1-3: Organe de coupure [cite: 597]
    oc_val = get_bits(register_int, 1, 3)
    status["Organe de coupure"] = organe_coupure_map.get(oc_val, f"Valeur inconnue ({oc_val})")

    # [cite_start]Bit 4: État du cache-bornes distributeur [cite: 597]
    status["État du cache-bornes distributeur"] = "ouvert" if get_bits(register_int, 4) == 1 else "fermé"

    # [cite_start]Bit 6: Surtension sur une des phases [cite: 597]
    status["Surtension sur une des phases"] = "surtension" if get_bits(register_int, 6) == 1 else "pas de surtension"

    # [cite_start]Bit 7: Dépassement de la puissance de référence [cite: 597]
    status["Dépassement de la puissance de référence"] = "dépassement en cours" if get_bits(register_int, 7) == 1 else "pas de dépassement"
    
    # [cite_start]Bit 8: Fonctionnement producteur/consommateur [cite: 597]
    status["Mode de fonctionnement"] = "producteur" if get_bits(register_int, 8) == 1 else "consommateur"
    
    # [cite_start]Bit 9: Sens de l'énergie active [cite: 597]
    status["Sens de l'énergie active"] = "négative (injectée)" if get_bits(register_int, 9) == 1 else "positive (soutirée)"

    # [cite_start]Bits 10-13: Tarif en cours contrat fourniture [cite: 597]
    tarif_fourniture = get_bits(register_int, 10, 4) + 1
    status["Tarif contrat fourniture"] = f"Énergie ventilée sur Index {tarif_fourniture}"

    # [cite_start]Bits 14-15: Tarif en cours contrat distributeur [cite: 604]
    tarif_distributeur = get_bits(register_int, 14, 2) + 1
    status["Tarif contrat distributeur"] = f"Énergie ventilée sur Index {tarif_distributeur}"
    
    # [cite_start]Bit 16: Mode dégradé de l'horloge [cite: 604]
    status["État de l'horloge"] = "mode dégradé" if get_bits(register_int, 16) == 1 else "correcte"
    
    # [cite_start]Bit 17: État de la sortie télé-information [cite: 604]
    status["Mode TIC"] = "standard" if get_bits(register_int, 17) == 1 else "historique"
    
    # [cite_start]Bits 19-20: État de la sortie communication Euridis [cite: 604]
    euridis_val = get_bits(register_int, 19, 2)
    status["État communication Euridis"] = euridis_map.get(euridis_val, f"Valeur inconnue ({euridis_val})")
    
    # [cite_start]Bits 21-22: Statut du CPL [cite: 604]
    cpl_val = get_bits(register_int, 21, 2)
    status["Statut du CPL"] = cpl_status_map.get(cpl_val, f"Valeur inconnue ({cpl_val})")
    
    # [cite_start]Bit 23: Synchronisation CPL [cite: 604]
    status["Synchronisation CPL"] = "synchronisé" if get_bits(register_int, 23) == 1 else "non synchronisé"
    
    # [cite_start]Bits 24-25: Couleur du jour pour le contrat historique tempo [cite: 604]
    tempo_jour_val = get_bits(register_int, 24, 2)
    status["Tempo: Couleur du jour"] = tempo_color_map.get(tempo_jour_val, f"Valeur inconnue ({tempo_jour_val})")
    
    # [cite_start]Bits 26-27: Couleur du lendemain pour le contrat historique tempo [cite: 604]
    tempo_lendemain_val = get_bits(register_int, 26, 2)
    status["Tempo: Couleur du lendemain"] = tempo_color_map.get(tempo_lendemain_val, f"Valeur inconnue ({tempo_lendemain_val})")
    
    # [cite_start]Bits 28-29: Préavis pointes mobiles [cite: 604]
    preavis_pm_val = get_bits(register_int, 28, 2)
    status["Préavis Pointe Mobile"] = preavis_pm_map.get(preavis_pm_val, f"Valeur inconnue ({preavis_pm_val})")
    
    # [cite_start]Bits 30-31: Pointe mobile (PM) [cite: 604]
    pm_val = get_bits(register_int, 30, 2)
    status["Pointe Mobile"] = pointe_mobile_map.get(pm_val, f"Valeur inconnue ({pm_val})")

    return status

# --- Exemple d'utilisation ---
if __name__ == '__main__':
    # Exemple de registre de statuts: "00000000" (état nominal, consommateur)
    register_example_1 = "00000000"
    
    # Exemple plus complexe : 00101101 -> en binaire 0001 0000 0001 0000 0001 0001 0000 0001
    # - Bit 0 (Contact sec) = 1 (ouvert)
    # - Bit 8 (Mode) = 1 (producteur)
    # - Bit 12 (Tarif) = 1 (Index 5)
    # - Bit 16 (Horloge) = 1 (dégradé)
    # - Bit 20 (Euridis) = 1 (activée sans sécurité)
    # - Bit 24 (Tempo jour) = 1 (Bleu)
    # - Bit 28 (Préavis PM) = 1 (PM1)
    register_example_2 = "193AC401"

    print(f"--- Analyse du registre '{register_example_1}' ---")
    try:
        parsed_data_1 = parse_linky_status_register(register_example_1)
        for key, value in parsed_data_1.items():
            print(f"{key:<42}: {value}")
    except ValueError as e:
        print(f"Erreur: {e}")

    print("\n" + "="*50 + "\n")

    print(f"--- Analyse du registre '{register_example_2}' ---")
    try:
        parsed_data_2 = parse_linky_status_register(register_example_2)
        for key, value in parsed_data_2.items():
            print(f"{key:<42}: {value}")
    except ValueError as e:
        print(f"Erreur: {e}")