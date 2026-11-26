# Sonoma Solar Radiation — Sonoma Substations

WorldWideView Rust data-source package for `arcgis.4d29b1ed15fd.l2`.

ArcGIS FeatureServer layer 'Sonoma_Substations' from 'Sonoma Solar Radiation_WFL1'. Most suitable sites for solar farms in Sonoma County. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d29b1ed15fd4a41a6390cb83af7fe0c
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Sonoma_Solar_Radiation_WFL1/FeatureServer
- Layer: `Sonoma_Substations` (`esriGeometryPoint`)
- Owner: `jtran30_usfca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
