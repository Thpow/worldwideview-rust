# State of LCATS AGO Data Map — BikePed Crashes

WorldWideView Rust data-source package for `arcgis.76e89affc769.l1`.

ArcGIS FeatureServer layer 'BikePed Crashes' from 'State of LCATS AGO Data Map_WFL1'. All the data which individual webmaps will be made from.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76e89affc7694f74ba3741735f1034b3
- Service: https://services3.arcgis.com/iUkE0nWi3n5kcc8B/arcgis/rest/services/State_of_LCATS_AGO_Data_Map_WFL1/FeatureServer
- Layer: `BikePed Crashes` (`esriGeometryPoint`)
- Owner: `zshultz13`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
