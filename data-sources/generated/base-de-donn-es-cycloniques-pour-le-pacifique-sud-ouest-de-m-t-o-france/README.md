# Base de données cycloniques pour le Pacifique sud-ouest de Météo-France — pacifique sud ouest

WorldWideView Rust data-source package for `arcgis.41b693ca8f98.l3`.

ArcGIS FeatureServer layer 'pacifique_sud_ouest_points' from 'Base de données cycloniques pour le Pacifique sud-ouest de Météo-France'. Base de données contenant l'historique des positions, des trajectoires et des caractéristiques des phénomènes tropicaux ayant concerné le Pacifique sud-ouest à partir de la saison 1977-1978.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41b693ca8f984c5e82f736c87dd17a1d
- Service: https://services1.arcgis.com/TZcrgU6CIbqWt9Qv/arcgis/rest/services/meteo_suivis_cyclones_vue_publique/FeatureServer
- Layer: `pacifique_sud_ouest_points` (`esriGeometryPoint`)
- Owner: `explo_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
