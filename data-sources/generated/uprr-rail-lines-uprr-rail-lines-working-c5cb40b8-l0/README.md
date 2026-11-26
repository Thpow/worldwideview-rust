# UPRR Rail Lines — UPRR Rail Lines Working

WorldWideView Rust data-source package for `arcgis.c5cb40b885ed.l0`.

ArcGIS FeatureServer layer 'UPRR_Rail_Lines_Working' from 'UPRR_Rail_Lines'. This feature service is for use my UPRR IPP, NEID, their consulting firms, and agencies/industries coordinating projects with UPRR. It is to communicate appropriate POC territories amont other details relating to UPRR Coordination

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5cb40b885ed4129860bc118449e9b6c
- Service: https://services6.arcgis.com/1CRXHFTS6IXyoxl5/arcgis/rest/services/UPRR_Rail_Lines/FeatureServer
- Layer: `UPRR_Rail_Lines_Working` (`esriGeometryPolyline`)
- Owner: `DPardy_alfredbenesch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
