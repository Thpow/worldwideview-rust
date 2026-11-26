# BC historical and current wildfires

WorldWideView Rust data-source package for `arcgis.dbd1f2922959.l1`.

ArcGIS FeatureServer layer 'Historical Wildfires (1919-2024)' from 'BC historical and current wildfires_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dbd1f29229594f2e9c938cc9202f16c1
- Service: https://services5.arcgis.com/5WAvBpGcJpQc12gN/arcgis/rest/services/BC_historical_and_current_wildfires_WFL1/FeatureServer
- Layer: `Historical Wildfires (1919-2024)` (`esriGeometryPolygon`)
- Owner: `74D58D28C6127785@lmu.de_LMU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
