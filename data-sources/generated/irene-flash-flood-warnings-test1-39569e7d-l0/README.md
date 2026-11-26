# Irene Flash Flood Warnings — Test1

WorldWideView Rust data-source package for `arcgis.39569e7dc63b.l0`.

ArcGIS FeatureServer layer 'Test1' from 'Irene Flash Flood Warnings'. Flash Flood Warnings issued by BTV during Tropical Storm Irene.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39569e7dc63b42539fcc12ad9d8bbd1e
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Test1/FeatureServer
- Layer: `Test1` (`esriGeometryPolygon`)
- Owner: `nichole.cronce_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
