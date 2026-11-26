# Road Network — Road Network2016

WorldWideView Rust data-source package for `arcgis.c83c1ebfc143.l0`.

ArcGIS FeatureServer layer 'RoadNetwork2016' from 'Road Network'. This dataset of Donegal's road network contains a routinely updated extract from the Pavement Management System.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c83c1ebfc14348ecbd3f03a22f4494c5
- Service: https://services2.arcgis.com/WRtfelnPg3R7bCEW/arcgis/rest/services/RoadNetwork2016/FeatureServer
- Layer: `RoadNetwork2016` (`esriGeometryPolyline`)
- Owner: `DonegalGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
