# Creek Fire 2020 (Public) — Creek Fire FINAL

WorldWideView Rust data-source package for `arcgis.abc79b7ffe30.l0`.

ArcGIS FeatureServer layer 'Creek_Fire_FINAL' from 'Creek Fire 2020 (Public)'. Provides a reasonable view of the spatial distribution of past large fires. Due to missing perimeters (see Use Limitations) this layer should be used carefully for statistical analysis and reporting. Please contact the CAL FIRE Fire and Resource Assessment Program for a detailed exaplaination of the limitations of the data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abc79b7ffe304dc9b6e9dcd7f5bba687
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Creek_Fire_FINAL/FeatureServer
- Layer: `Creek_Fire_FINAL` (`esriGeometryPolygon`)
- Owner: `CountyofMariposa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
