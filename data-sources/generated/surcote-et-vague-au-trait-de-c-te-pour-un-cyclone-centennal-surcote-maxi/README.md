# Surcote et vague au trait de côte pour un cyclone centennal — Surcote maximale pour un cyclone

WorldWideView Rust data-source package for `arcgis.14e3fc49ed6a.l3`.

ArcGIS FeatureServer layer 'Surcote maximale pour un cyclone centennal' from 'Surcote et vague au trait de côte pour un cyclone centennal'. Valeur de surcote et de conditions de vagues au trait de côte tous les 100 m pour un évènement cyclonique de période de retour 100 ans. D'autres périodes sont disponibles sur demande (50, 200, 800, 2500 ans).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14e3fc49ed6a444d9875c11a97fb6a69
- Service: https://services1.arcgis.com/TZcrgU6CIbqWt9Qv/arcgis/rest/services/Surcote_cyclonique_periode_hauteur/FeatureServer
- Layer: `Surcote maximale pour un cyclone centennal` (`esriGeometryPoint`)
- Owner: `explo_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
