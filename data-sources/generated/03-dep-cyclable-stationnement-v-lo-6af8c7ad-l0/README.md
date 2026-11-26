# 03 dep cyclable — stationnement vélo

WorldWideView Rust data-source package for `arcgis.6af8c7adbe2d.l0`.

ArcGIS FeatureServer layer 'stationnement vélo' from '03_dep_cyclable'. Aménagements cyclables sur Lorient dans le cadre du plan vélos pocket

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6af8c7adbe2d407f80ec0d4b2f7e8fa3
- Service: https://services5.arcgis.com/OVnBiPdDkYQqbZEE/arcgis/rest/services/03_dep_cyclable/FeatureServer
- Layer: `stationnement vélo` (`esriGeometryPoint`)
- Owner: `Lorient056`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
