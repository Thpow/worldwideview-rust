# Forests of North America by FAO ecological zones — NA Forests

WorldWideView Rust data-source package for `arcgis.e9a3b1c44dcf.l0`.

ArcGIS FeatureServer layer 'NA_Forests' from 'Forests of North America by FAO ecological zones'. This data set shows forests of North America, classified according to FAO ecological zones (EZ).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9a3b1c44dcf465bb17c64637cef678b
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Forests_of_North_America/FeatureServer
- Layer: `NA_Forests` (`esriGeometryPolygon`)
- Owner: `USFS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
