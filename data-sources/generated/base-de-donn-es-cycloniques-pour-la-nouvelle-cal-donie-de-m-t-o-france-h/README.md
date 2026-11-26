# Base de données cycloniques pour la Nouvelle-Calédonie de Météo France — Historique des

WorldWideView Rust data-source package for `arcgis.63e27e667132.l0`.

ArcGIS FeatureServer layer 'Historique des positions' from 'Base de données cycloniques pour la Nouvelle-Calédonie de Météo France'. Base de données contenant l'historique des positions, des trajectoires et des caractéristiques des phénomènes tropicaux ayant concerné la zone de pré-alerte cyclonique de la Nouvelle-Calédonie à partir de la saison 1977-1978. Est également incluse la zone de pré-alerte cyclonique.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63e27e6671324498838e4944035a3cc0
- Service: https://services1.arcgis.com/TZcrgU6CIbqWt9Qv/arcgis/rest/services/Cyclones/FeatureServer
- Layer: `Historique des positions` (`esriGeometryPoint`)
- Owner: `explo_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
