# Sewer Manholes — ssManhole

WorldWideView Rust data-source package for `arcgis.1f7dca71d210.l0`.

ArcGIS FeatureServer layer 'ssManhole' from 'Sewer Manholes'. This dataset was created to inventory Forsyth County's wastewater infrastructure. The data has been created by digitizing as-built drawings and CAD files in...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f7dca71d21042faba776308b8cffa52
- Service: https://geo.forsythco.com/gis2/rest/services/Public/Sewer_Manholes_Public/FeatureServer
- Layer: `ssManhole` (`esriGeometryPoint`)
- Owner: `Layer_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
