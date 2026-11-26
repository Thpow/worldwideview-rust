# TIGER Counties — TIGER Cnty 2020

WorldWideView Rust data-source package for `arcgis.af52bc1e3138.l2`.

ArcGIS FeatureServer layer 'TIGER_Cnty_2020' from 'TIGER_Counties'. North Carolina county boundaries derived from the US Census Bureau's TIGER/Line files. Included are layers from the last three decennial censuses.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af52bc1e31384e558f7cccff9e7a39c4
- Service: https://services5.arcgis.com/gRcZqepTaRC6tVZL/arcgis/rest/services/TIGER_Counties/FeatureServer
- Layer: `TIGER_Cnty_2020` (`esriGeometryPolygon`)
- Owner: `ncleg.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
