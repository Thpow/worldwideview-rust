# Nctcog Gisdata — Nctcog Railroads 2017

WorldWideView Rust data-source package for `arcgis.ecef75c789d3.l7`.

ArcGIS FeatureServer layer 'NCTCOG_RAILROADS_2017' from 'NCTCOG_GISDATA'. North Central Texas Council of Governments regional layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecef75c789d34db996c65e43565f2291
- Service: https://services1.arcgis.com/PLOR6Lqgjdua9pO5/arcgis/rest/services/NCTCOG_GISDATA/FeatureServer
- Layer: `NCTCOG_RAILROADS_2017` (`esriGeometryPolyline`)
- Owner: `padministrator_decaturtx`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
