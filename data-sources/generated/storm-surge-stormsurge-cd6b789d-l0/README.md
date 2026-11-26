# Storm Surge

WorldWideView Rust data-source package for `arcgis.cd6b789ddcde.l0`.

ArcGIS FeatureServer layer 'StormSurge' from 'Storm Surge'. Storm surge data for Bay County, FL Description: This polygon shapefile or featureset depicting Surge Zones, was created using a Surge Modeling application created for the Florida Statewide Regional Evacuation Update Study. The data was derived from National Hurricane Center SLOSH model runs on all the NOAA SLOSH basins throughout Florida. The runs

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd6b789ddcde436da33feeac0f7ec39c
- Service: https://services1.arcgis.com/QB0VWfqR9MD4lF0F/arcgis/rest/services/StormSurge/FeatureServer
- Layer: `StormSurge` (`esriGeometryPolygon`)
- Owner: `BayCounty_GISadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
