# US Drought Monitor (chloe trubel)

WorldWideView Rust data-source package for `arcgis.35f1a6ddbfdb.l0`.

ArcGIS FeatureServer layer 'US_Drought_Monitor' from 'US Drought Monitor'. Map that shows where drought occurs and how bad it is across the U.S.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35f1a6ddbfdb4ffc842b5384ac66ddd8
- Service: https://services4.arcgis.com/eeULstZhYSemxYF5/arcgis/rest/services/US_Drought_Monitor/FeatureServer
- Layer: `US_Drought_Monitor` (`esriGeometryPolygon`)
- Owner: `chloe_trubel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
