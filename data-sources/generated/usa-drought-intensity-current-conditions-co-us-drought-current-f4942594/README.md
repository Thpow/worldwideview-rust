# USA Drought Intensity Current Conditions CO — US Drought Current

WorldWideView Rust data-source package for `arcgis.f49425949736.l0`.

ArcGIS FeatureServer layer 'US_Drought_Current' from 'USA Drought Intensity Current Conditions CO'. Current week's data that reveals the extent of drought condition across the United States from the U.S. Drought Monitor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f494259497364fd7a6b19d1922106a3b
- Service: https://services3.arcgis.com/NaFf4UaPo3IgQXqn/arcgis/rest/services/USA_Drought_Intensity_Current_Conditions_CO/FeatureServer
- Layer: `US_Drought_Current` (`esriGeometryPolygon`)
- Owner: `ochoa.lalli`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
