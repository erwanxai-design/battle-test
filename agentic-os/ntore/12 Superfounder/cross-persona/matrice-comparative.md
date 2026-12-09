# Matrice comparative des 13 agents

> Générée à partir de `registry.json`. Pour régénérer : `python3 scripts/orchestrator.py compare <secteur|ville|audience|offre|socle>`.

| Agent | Dirigeant | Entreprise | Secteur | Lieu | Audience | Socle |
|---|---|---|---|---|---|---|
| alexandre-uzan | Alexandre Uzan | Actiom / EZRA Formation | Formation pro (Qualiopi, CPF, OPCO) | Région parisienne | B2B + B2C | 6.4.0 |
| amelle-elkhabli | Amelle Elkhabli | OpenCertif | Certifications IT | Palaiseau (91) | B2B + B2C | 6.4.0 |
| antony-frandsen | Antony Frandsen | La Villa Vape | Boutiques vape / franchise | Castres (81) | B2C + B2B | 6.4.0 |
| aymar-destremau | Aymar Destremau | Banger ! | Vidéo pub Meta/TikTok | Lille | B2B marques | 7.0.0 |
| jean-yves-pelicier | Jean-Yves Pélicier | INOVAFI | Aides publiques | Noisy-le-Grand (93) | B2B PME/ETI | 6.4.0 |
| laurent-dasnois | Laurent Dasnois | Gallys | Transmission PME | Liège (BE) | B2B dirigeants PME | 6.4.0 |
| leonard-azria | Leonard Azria | AccessMedia | Contenus éditoriaux (Figaro) | Paris | B2B annonceurs | 6.4.0 |
| marc-merzoug | Marc Merzoug | Cleversign | IA hôtellerie | Paris | B2B hôtels | 6.4.0 |
| olivier-melina | Olivier Melina | BZH Groupe Immobilier | Immobilier d'entreprise | Vannes (56) | B2B | 6.4.0 |
| patrick-lorrain | Patrick Lorrain | Auto Marquage | Flocage véhicules pro | Bordeaux + 3 villes | B2B flottes | 6.4.0 |
| polia-todorova | Polia Todorova | Print and Pack EU | Imprimerie / packaging | Sofia (BG) | B2B fabricants | 6.4.0 |
| thomas-lejeune | Thomas Lejeune | Webdeclic | Agence WordPress | Rouen / Paris | B2B PME | 6.4.0 |
| vincent-richet | Vincent Richet | Groupe One XPerience | Événementiel / transformation | Marseille / Aix | B2B entreprises | 6.4.0 |

## Lectures rapides

- **Géographie** : 5 agents en Île-de-France / Paris, 3 dans le Sud (Marseille, Vannes, Bordeaux), 1 en Belgique, 1 en Bulgarie, 1 à Lille, 1 dans le Tarn.
- **Audience dominante** : B2B (11 agents sur 13). Seuls Antony Frandsen (B2C boutiques) et Amelle Elkhabli (candidats) ont un pied B2C significatif.
- **Socle** : 12 agents en 6.4.0, 1 agent (Aymar Destremau) en 7.0.0. Le noyau global est en 7.0.1.
- **Clusters** : PME francophones (Gallys, INOVAFI, Webdeclic, Actiom, OpenCertif), marques D2C (Banger, Print and Pack, Webdeclic), hôtellerie/événementiel (Cleversign, One XPerience, BZH). Voir `synergies.md`.
