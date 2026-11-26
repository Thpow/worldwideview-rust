# Water Regions — Surface Water Quality Sites

WorldWideView Rust data-source package for `arcgis.f6976935b90a.l16`.

ArcGIS FeatureServer layer 'Surface Water Quality Sites' from 'WaterRegions'. Layers used in the water regions web application

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6976935b90a45ccab5ca678fead671d
- Service: https://services5.arcgis.com/ljirwBn328byHlxq/arcgis/rest/services/WaterRegions/FeatureServer
- Layer: `Surface Water Quality Sites` (`esriGeometryPoint`)
- Owner: `RegionalDistrictofNanaimo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
