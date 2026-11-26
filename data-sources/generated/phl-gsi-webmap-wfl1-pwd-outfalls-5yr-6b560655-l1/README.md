# PHL GSI WebMap — PWD Outfalls 5YR

WorldWideView Rust data-source package for `arcgis.6b56065540ff.l1`.

ArcGIS FeatureServer layer 'PWD Outfalls 5YR' from 'PHL_GSI_WebMap_WFL1'. Many combined sewer systems (CSS) remain from the country’s early infrastructure and are designed to occasionally overflow, discharging wastewater to local waterways and water supplies. This project identified regions in Philadelphia where targeted private investment in green stormwater infrastructure (GSI) would support the city’s efforts to reduc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b56065540ff41b9913233fa2424694d
- Service: https://services.arcgis.com/707Mk8fFdkSwTkI9/arcgis/rest/services/PHL_GSI_WebMap_WFL1/FeatureServer
- Layer: `PWD Outfalls 5YR` (`esriGeometryMultipoint`)
- Owner: `lperez1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
