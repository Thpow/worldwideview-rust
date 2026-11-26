# Carte narrative du projet de remplacement de N2A — Emplacements clés du projet

WorldWideView Rust data-source package for `arcgis.0625dc118a19.l0`.

ArcGIS FeatureServer layer 'Emplacements clés du projet ' from 'Carte narrative du projet de remplacement de N2A_WFL1'. Carte de localisation générale du projet de remplacement de Normandie 2 (N2A), présentant le tracé du nouveau câble électrique sous-marin entre Jersey et la Normandie, ainsi que les principaux points de raccordement à terre. Cette carte fournit une vue d’ensemble du projet et de sa situation géographique.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0625dc118a19426180a9aeacd985cc74
- Service: https://services-eu1.arcgis.com/8Oq5j0Zth7M3BjyH/arcgis/rest/services/Carte_narrative_du_projet_de_remplacement_de_N2A_WFL1/FeatureServer
- Layer: `Emplacements clés du projet ` (`esriGeometryPoint`)
- Owner: `matthew.lemaitre@electricity.gg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
