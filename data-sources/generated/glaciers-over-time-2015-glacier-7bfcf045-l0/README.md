# Glaciers Over Time — 2015 Glacier

WorldWideView Rust data-source package for `arcgis.7bfcf0455eff.l0`.

ArcGIS FeatureServer layer '2015 Glacier' from 'Glaciers Over Time'. Glacier National Park (Montana) time series of glacier footprint over time. Data courtesy USGS: https://www.usgs.gov/data/glacier-margin-time-series-1966-1998-2005-2015-named-glaciers-glacier-national-park-mt-usa. Also this data from Little Ice Age: https://www.sciencebase.gov/catalog/item/5b1564ebe4b092d9651e1cee

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7bfcf0455eff4fdcb22ecadd4237c5f4
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/Glaciers_Over_Time/FeatureServer
- Layer: `2015 Glacier` (`esriGeometryPolygon`)
- Owner: `CN0401@mt.gov_MTDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
