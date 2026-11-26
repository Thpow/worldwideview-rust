# Coillte Wind Damage Assessment

WorldWideView Rust data-source package for `arcgis.d3570f27a06b.l0`.

ArcGIS FeatureServer layer 'Wind Damage Assessment' from 'Coillte Wind Damage Assessment'. Windblow mapping used primarily high‑resolution SkySat data, supported by Sentinel‑2/PlanetScope and some drone imagery. The spatial layer is indicative only.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3570f27a06b48dfbba6f6cd89d9285f
- Service: https://services7.arcgis.com/6LSAdqgf43oKRpP6/arcgis/rest/services/Coillte_Wind_Damage_Assessment/FeatureServer
- Layer: `Wind Damage Assessment` (`esriGeometryPolygon`)
- Owner: `Coillte_Teoranta`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
