# Hauraki Treaty Settlement — HTS Line

WorldWideView Rust data-source package for `arcgis.db8731e559b4.l1`.

ArcGIS FeatureServer layer 'HTS_Line' from 'Hauraki_Treaty_Settlement'. This online service depicts the location of Treaty of Waitangi grievances with the tribes of the greater Hauraki region (which includes the Coromandel).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db8731e559b44a8d8aab57437ff8f3c9
- Service: https://services5.arcgis.com/MYtLmLEStmKgdmln/arcgis/rest/services/Hauraki_Treaty_Settlement/FeatureServer
- Layer: `HTS_Line` (`esriGeometryPolyline`)
- Owner: `geospatialadmin@tcdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
